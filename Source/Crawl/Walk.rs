//! Walk - the parallel queue walker.
//!
//! Every worker takes a directory from a shared queue, scans it and pushes the
//! subdirectories back. `Pending` counts the directories that are queued or
//! being scanned; a worker that finds the queue empty returns only when
//! `Pending` is zero, which means no other worker can still produce work.
//!
//! The walk never follows a link and never opens a directory the fence
//! refused, which is what makes it cheap: the cost is one `read_dir` per
//! entered directory plus one `file_type` per entry, and on macOS the type
//! comes from the directory read itself rather than from a `stat`.

use std::{
	path::PathBuf,
	sync::{
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
	time::Instant,
};

use crate::Crawl::{
	Entry::Struct as Entry,
	Found::Struct as Found,
	Request::Struct as Request,
};

/// Crawl `Request`, asking `Fence` which directory may be entered and `Visit`
/// which entry belongs in the answer.
///
/// `Fence` is consulted only for a directory, and `Visit` for every entry that
/// was reached. A refused directory is not opened, so its whole subtree costs
/// nothing.
pub fn Each<F, V>(Request:&Request, Fence:F, Visit:V) -> Found
where
	F: Fn(&Entry) -> bool + Sync,
	V: Fn(&Entry) -> bool + Sync, {
	let Started = Instant::now();

	let Queue:Mutex<Vec<(PathBuf, PathBuf)>> =
		Mutex::new(vec![(Request.Root.clone(), PathBuf::new())]);
	let Paths:Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
	let Pending = AtomicUsize::new(1);
	let Scanned = AtomicUsize::new(0);

	let Workers = match Request.Workers {
		0 => num_cpus::get().max(1),

		Count => Count,
	};

	let Walk = Shared {
		Queue:&Queue,
		Paths:&Paths,
		Pending:&Pending,
		Scanned:&Scanned,
		Fence:&Fence,
		Visit:&Visit,
	};

	std::thread::scope(|Scope| {
		for _ in 0..Workers {
			Scope.spawn(|| Walk.Scan());
		}
	});

	let mut Paths =
		Paths.into_inner().unwrap_or_else(|Error| Error.into_inner());

	if Request.Sorted {
		Paths.sort();
		Paths.dedup();
	}

	Found {
		Paths,
		Scanned:Scanned.load(Ordering::Relaxed),
		Elapsed:Started.elapsed(),
	}
}

/// Releases one directory's slot in `Pending`, even on an unwind.
struct Working<'A>(&'A AtomicUsize);

impl Drop for Working<'_> {
	fn drop(&mut self) { self.0.fetch_sub(1, Ordering::SeqCst); }
}

/// The shared state of one walk, borrowed by every worker thread.
///
/// Implementation detail: it exists only for the parallel section of `Each`.
struct Shared<'A, F, V> {
	Queue:&'A Mutex<Vec<(PathBuf, PathBuf)>>,
	Paths:&'A Mutex<Vec<PathBuf>>,
	Pending:&'A AtomicUsize,
	Scanned:&'A AtomicUsize,
	Fence:&'A F,
	Visit:&'A V,
}

impl<F, V> Shared<'_, F, V>
where
	F: Fn(&Entry) -> bool + Sync,
	V: Fn(&Entry) -> bool + Sync,
{
	/// Scans directories from `Queue` until no work is left anywhere.
	fn Scan(&self) {
		loop {
			let (Directory, Relative) = {
				let mut Queue = self
					.Queue
					.lock()
					.unwrap_or_else(|Error| Error.into_inner());

				match Queue.pop() {
					Some(Work) => Work,

					None if self.Pending.load(Ordering::SeqCst) == 0 => return,

					None => {
						drop(Queue);

						std::thread::yield_now();

						continue;
					},
				}
			};

			// `Pending` is released by the guard, not by the end of the loop
			// body: a caller's `Fence` or `Visit` that panics unwinds through
			// here, and a leaked count would leave every other worker spinning
			// for a directory that will never arrive.
			let _Working = Working(self.Pending);

			let Entries = match std::fs::read_dir(&Directory) {
				Ok(Entries) => Entries,

				Err(_) => continue,
			};

			for Each in Entries.flatten() {
				let Name = Each.file_name();

				let Path = Each.path();

				let FileType = match Each.file_type() {
					Ok(FileType) => FileType,

					Err(_) => continue,
				};

				let IsDirectory = FileType.is_dir();

				let Below = Relative.join(&Name);

				let Entry = Entry::Fn(
					&Path,
					&Below,
					&Name,
					IsDirectory,
					FileType.is_file(),
				);

				if (self.Visit)(&Entry) {
					self.Paths
						.lock()
						.unwrap_or_else(|Error| Error.into_inner())
						.push(Path.clone());
				}

				// A refused directory is never descended into, so its whole
				// subtree is never opened.
				if IsDirectory && (self.Fence)(&Entry) {
					// Count the child as pending *before* it becomes visible
					// in the queue: otherwise another worker can observe an
					// empty queue and a zero pending count while work is still
					// on its way in.
					self.Pending.fetch_add(1, Ordering::SeqCst);

					self.Queue
						.lock()
						.unwrap_or_else(|Error| Error.into_inner())
						.push((Path, Below));
				}

				self.Scanned.fetch_add(1, Ordering::Relaxed);
			}
		}
	}
}

#[cfg(test)]
mod Tests {
	use std::{fs, path::PathBuf};

	use super::Each;
	use crate::Crawl::{Entry::Struct as Entry, Request::Struct as Request};

	/// Creates a unique temporary tree and returns its root.
	fn Tree(Label:&str) -> PathBuf {
		let Root = std::env::temp_dir().join(format!(
			"prun_crawl_test_{}_{}",
			Label,
			std::process::id()
		));

		let _ = fs::remove_dir_all(&Root);

		fs::create_dir_all(&Root).expect("create temp tree");

		Root
	}

	#[test]
	fn Records_Every_File_And_Refuses_A_Pruned_Subtree() {
		let Root = Tree("prune");

		fs::create_dir_all(Root.join("Keep")).expect("Keep");

		fs::write(Root.join("Keep").join("One.rs"), b"").expect("One.rs");

		fs::create_dir_all(Root.join("node_modules").join("Package"))
			.expect("Package");

		fs::write(
			Root.join("node_modules").join("Package").join("Two.js"),
			b"",
		)
		.expect("Two.js");

		let Found = Each(
			&Request::Fn(Root.clone()),
			|Entry:&Entry| Entry.Name != "node_modules",
			|Entry:&Entry| Entry.File,
		);

		assert_eq!(Found.Paths, vec![Root.join("Keep").join("One.rs")]);

		assert_eq!(Found.Scanned, 3);

		let _ = fs::remove_dir_all(&Root);
	}

	#[test]
	fn Reports_The_Path_Below_The_Root() {
		let Root = Tree("relative");

		fs::create_dir_all(Root.join("A").join("B")).expect("A/B");

		fs::write(Root.join("A").join("B").join("Mark"), b"").expect("Mark");

		let Found = Each(
			&Request::Fn(Root.clone()),
			|_:&Entry| true,
			|Entry:&Entry| {
				match Entry.Name == "Mark" {
					true => {
						assert_eq!(
							Entry.Relative,
							std::path::Path::new("A").join("B").join("Mark")
						);
					},

					false => {},
				}

				Entry.File
			},
		);

		assert_eq!(Found.Paths, vec![Root.join("A").join("B").join("Mark")]);

		let _ = fs::remove_dir_all(&Root);
	}

	#[test]
	#[should_panic(expected = "a scoped thread panicked")]
	fn A_Panicking_Visit_Ends_The_Walk() {
		let Root = Tree("panic");

		fs::write(Root.join("A"), b"").expect("A");

		// Without the `Working` guard this call never returns: the panicking
		// worker unwinds before releasing its slot in `Pending`, and every
		// other worker spins waiting for a directory that will never arrive.
		let _ = Each(
			&Request::Fn(Root.clone()),
			|_:&Entry| true,
			|_:&Entry| panic!("the caller's assertion"),
		);

		let _ = fs::remove_dir_all(&Root);
	}

	#[test]
	fn Sorts_And_De_Duplicates_Only_When_Asked() {
		let Root = Tree("sorted");

		fs::write(Root.join("B"), b"").expect("B");

		fs::write(Root.join("A"), b"").expect("A");

		let mut Request = Request::Fn(Root.clone());

		let Sorted = Each(&Request, |_:&Entry| true, |_:&Entry| true);

		assert_eq!(Sorted.Paths, vec![Root.join("A"), Root.join("B")]);

		Request.Sorted = false;

		let Unsorted = Each(&Request, |_:&Entry| true, |_:&Entry| true);

		assert_eq!(Unsorted.Paths.len(), 2);

		let _ = fs::remove_dir_all(&Root);
	}
}
