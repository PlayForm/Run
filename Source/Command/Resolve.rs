//! Resolves a pattern into the directories that contain a match.
//!
//! The walk is parallel: every worker takes a directory from a shared queue,
//! scans it and pushes the subdirectories back. `Shared` is the coordination
//! state, and it is an implementation detail used only by `Fn`.

use std::{
	ffi::OsStr,
	path::PathBuf,
	sync::{
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
	time::Instant,
};

use globset::{Glob, GlobSet, GlobSetBuilder};
use tokio::sync::mpsc::Sender;

use crate::Command::{Event::Struct as Event, Option::Struct as CommandOption};

/// A type alias for the return type of the `Fn` function.
///
/// The returned paths are target *directories*: the parent of every entry whose
/// file name matches `Pattern`. Resolving the parent during the walk means the
/// execution strategies never materialise the whole tree.
pub type Return = Vec<PathBuf>;

/// Number of scanned entries between two progress events.
const PROGRESS_STEP:usize = 65_536;

/// Walks the tree rooted at `Option.Root` and returns the directories that
/// contain an entry named `Option.Pattern`.
///
/// The walk is parallel: every worker takes a directory from a shared queue,
/// scans it, and pushes the subdirectories back. On a large tree this is
/// several times faster than a single-threaded walk because the cost is
/// dominated by kernel path lookups, not by I/O bandwidth.
///
/// Excluded directories are pruned together with their whole subtree, and
/// progress is reported through `Tx` with `try_send` so that reporting never
/// blocks the walk (the consumer may not be running yet).
///
/// # Arguments
///
/// * `Option`: The command options carrying `Root`, `Exclude`, `Pattern` and
///   the `File` flag.
/// * `Tx`: The event channel used to report scan progress.
///
/// # Returns
///
/// A sorted, de-duplicated `Vec<PathBuf>` of target directories.
pub fn Fn(Option:&CommandOption, Tx:&Sender<Event>) -> Return {
	let _ = Tx.try_send(Event::ScanStarted { Root:Option.Root.clone() });

	let ExcludeSet = Exclude(&Option.Exclude);
	let Pattern = Option.Pattern.clone();
	let FileOnly = Option.File;
	let Started = Instant::now();

	let Queue:Mutex<Vec<PathBuf>> =
		Mutex::new(vec![PathBuf::from(&Option.Root)]);
	let Targets:Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
	let Pending = AtomicUsize::new(1);
	let Scanned = AtomicUsize::new(0);

	let Workers = num_cpus::get().max(1);

	let Walk = Shared {
		Queue:&Queue,
		Targets:&Targets,
		Pending:&Pending,
		Scanned:&Scanned,
		ExcludeSet:&ExcludeSet,
		Pattern:&Pattern,
		FileOnly,
		Tx,
	};

	std::thread::scope(|Scope| {
		for _ in 0..Workers {
			Scope.spawn(|| Walk.Scan());
		}
	});

	let mut Found =
		Targets.into_inner().unwrap_or_else(|Error| Error.into_inner());
	Found.sort();
	Found.dedup();

	let _ = Tx.try_send(Event::ScanFinished {
		Found:Found.len(),
		ElapsedMs:Started.elapsed().as_millis(),
	});

	Found
}

/// The shared state of one walk, borrowed by every worker thread.
///
/// Implementation detail: it exists only for the parallel section of `Fn` and
/// holds nothing but the references the workers coordinate through.
struct Shared<'A> {
	Queue:&'A Mutex<Vec<PathBuf>>,
	Targets:&'A Mutex<Vec<PathBuf>>,
	Pending:&'A AtomicUsize,
	Scanned:&'A AtomicUsize,
	ExcludeSet:&'A GlobSet,
	Pattern:&'A str,
	FileOnly:bool,
	Tx:&'A Sender<Event>,
}

impl Shared<'_> {
	/// Scans directories from `Queue` until no work is left anywhere.
	///
	/// `Pending` counts the directories that are queued or being scanned. A
	/// worker that finds the queue empty returns only when `Pending` is zero,
	/// which means no other worker can still produce a directory.
	fn Scan(&self) {
		let Wanted = OsStr::new(self.Pattern);

		loop {
			let Directory = {
				let mut Queue = self
					.Queue
					.lock()
					.unwrap_or_else(|Error| Error.into_inner());

				match Queue.pop() {
					Some(Directory) => Directory,
					None if self.Pending.load(Ordering::SeqCst) == 0 => return,
					None => {
						drop(Queue);
						std::thread::yield_now();
						continue;
					},
				}
			};

			let Entries = match std::fs::read_dir(&Directory) {
				Ok(Entries) => Entries,
				Err(_) => {
					self.Pending.fetch_sub(1, Ordering::SeqCst);
					continue;
				},
			};

			for Entry in Entries.flatten() {
				let Name = Entry.file_name();
				let Path = Entry.path();
				let IsWanted = Name.as_os_str() == Wanted;

				// An excluded entry is skipped together with its whole subtree
				// - but only when it is not what the user asked for: `-P .git`
				// must still find `.git`, even though `.git` is excluded from
				// the walk.
				let Excluded = self.ExcludeSet.is_match(&Path);

				if Excluded && !IsWanted {
					continue;
				}

				let FileType = match Entry.file_type() {
					Ok(FileType) => FileType,
					Err(_) => continue,
				};

				if IsWanted && (!self.FileOnly || FileType.is_file()) {
					match Path.parent() {
						Some(Parent) => {
							self.Targets
								.lock()
								.unwrap_or_else(|Error| Error.into_inner())
								.push(Parent.to_path_buf())
						},
						None => {},
					}
				}

				// An excluded directory is never descended into, not even when
				// it matched: its contents are excluded by definition.
				if FileType.is_dir() && !Excluded {
					// Count the child as pending *before* it becomes visible in
					// the queue: otherwise another worker can observe an empty
					// queue and a zero pending count while work is still on its
					// way in.
					self.Pending.fetch_add(1, Ordering::SeqCst);
					self.Queue
						.lock()
						.unwrap_or_else(|Error| Error.into_inner())
						.push(Path);
				}

				let Count = self.Scanned.fetch_add(1, Ordering::Relaxed) + 1;

				if Count.is_multiple_of(PROGRESS_STEP) {
					let Found = self
						.Targets
						.lock()
						.map(|Targets| Targets.len())
						.unwrap_or(0);
					let _ = self
						.Tx
						.try_send(Event::ScanProgress { Scanned:Count, Found });
				}
			}

			self.Pending.fetch_sub(1, Ordering::SeqCst);
		}
	}
}

/// Compiles the exclusion patterns, adding the directory form of each pattern.
///
/// A pattern such as `**/node_modules/**/*` matches the *contents* of
/// `node_modules` but not `node_modules` itself, so a walker that filters on
/// entry paths still descends one level into every excluded directory. Adding
/// the stripped form (`**/node_modules`) makes the entry itself match, so the
/// subtree is pruned before it is ever opened.
fn Exclude(Patterns:&[String]) -> GlobSet {
	let mut Builder = GlobSetBuilder::new();

	for Pattern in Patterns {
		Builder.add(GlobFor(Pattern));

		match DirectoryForm(Pattern) {
			Some(Directory) => {
				Builder.add(GlobFor(&Directory));
			},
			None => {},
		}
	}

	Builder.build().expect("Failed to build glob set.")
}

/// Compiles one exclusion pattern, matched case-insensitively.
///
/// The same tree is spelled `target`, `Target` and `TARGET` depending on the
/// tool that made it, and an exclusion list that only knows one spelling leaves
/// the others to be walked. The user's own `-E` patterns inherit this, so one
/// spelling covers all of them.
fn GlobFor(Pattern:&str) -> Glob {
	globset::GlobBuilder::new(Pattern)
		.case_insensitive(true)
		.build()
		.unwrap_or_else(|Error| {
			panic!("Failed to parse glob pattern '{}': {}", Pattern, Error)
		})
}

/// Strips the trailing content glob from a pattern so it also matches the
/// directory itself.
fn DirectoryForm(Pattern:&str) -> Option<String> {
	["/**/*", "/**", "/*"]
		.iter()
		.find_map(|Suffix| Pattern.strip_suffix(Suffix).map(str::to_owned))
}

#[cfg(test)]
mod Tests {
	use std::{
		fs,
		path::{Path, PathBuf},
	};

	use tokio::sync::mpsc::channel;

	use super::Fn;
	use crate::Command::Option::Struct as CommandOption;

	/// Creates a unique temporary tree and returns its root.
	fn Tree(Label:&str) -> PathBuf {
		let Root = std::env::temp_dir().join(format!(
			"prun_entry_test_{}_{}",
			Label,
			std::process::id()
		));
		let _ = fs::remove_dir_all(&Root);
		fs::create_dir_all(&Root).expect("create temp tree");
		Root
	}

	fn Option(Root:&Path, Pattern:&str, File:bool) -> CommandOption {
		CommandOption {
			Command:Vec::new(),
			Exclude:vec![
				"**/{node_modules,.git,target,dist,vendor}/**/*".to_owned(),
			],
			File,
			Parallel:false,
			Pattern:Pattern.to_owned(),
			Root:Root.to_string_lossy().into_owned(),
			Separator:std::path::MAIN_SEPARATOR,
			TUI:false,
		}
	}

	/// Runs the walk with a throwaway channel.
	fn Walk(Option:&CommandOption) -> Vec<PathBuf> {
		let (Tx, _Rx) = channel(8);
		Fn(Option, &Tx)
	}

	#[test]
	fn Finds_Parent_Of_Matching_Directory() {
		let Root = Tree("parents");
		fs::create_dir_all(Root.join("A").join(".git")).expect("A/.git");
		fs::create_dir_all(Root.join("B").join("C").join(".git"))
			.expect("B/C/.git");

		let Found = Walk(&Option(&Root, ".git", false));

		assert_eq!(Found, vec![Root.join("A"), Root.join("B").join("C")]);

		let _ = fs::remove_dir_all(&Root);
	}

	#[test]
	fn Prunes_Excluded_Subtree() {
		let Root = Tree("prune");
		fs::create_dir_all(Root.join("Keep").join(".git")).expect("Keep/.git");
		fs::create_dir_all(
			Root.join("node_modules").join("Package").join(".git"),
		)
		.expect("node_modules");

		let Found = Walk(&Option(&Root, ".git", false));

		assert_eq!(Found, vec![Root.join("Keep")]);

		let _ = fs::remove_dir_all(&Root);
	}

	#[test]
	fn Prunes_Case_Variant_Of_Excluded_Directory() {
		let Root = Tree("case");
		fs::create_dir_all(Root.join("Keep").join(".git")).expect("Keep/.git");
		fs::create_dir_all(Root.join("Target").join("Deps").join(".git"))
			.expect("Target");

		let Found = Walk(&Option(&Root, ".git", false));

		assert_eq!(Found, vec![Root.join("Keep")]);

		let _ = fs::remove_dir_all(&Root);
	}

	#[test]
	fn Matches_Only_Files_When_Requested() {
		let Root = Tree("files");
		fs::create_dir_all(Root.join("Dir").join("Mark")).expect("Dir/Mark");
		fs::create_dir_all(Root.join("File")).expect("File");
		fs::write(Root.join("File").join("Mark"), b"").expect("File/Mark");

		let Directories = Walk(&Option(&Root, "Mark", false));
		let Files = Walk(&Option(&Root, "Mark", true));

		assert_eq!(Directories, vec![Root.join("Dir"), Root.join("File")]);
		assert_eq!(Files, vec![Root.join("File")]);

		let _ = fs::remove_dir_all(&Root);
	}

	#[test]
	fn Returns_Empty_When_Nothing_Matches() {
		let Root = Tree("empty");
		fs::create_dir_all(Root.join("A").join("B")).expect("A/B");

		assert!(Walk(&Option(&Root, "Missing", false)).is_empty());

		let _ = fs::remove_dir_all(&Root);
	}
}
