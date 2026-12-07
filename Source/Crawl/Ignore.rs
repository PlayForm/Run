//! Ignore - the same answer with the tree's own rules in force.
//!
//! The engine is `ignore::WalkParallel`, because the precedence between a
//! `.gitignore`, a nested `.gitignore`, an `.ignore` and `.git/info/exclude`
//! is a rule set this crate does not restate. The callbacks are the same ones
//! `Walk` takes, so a caller switches engines by one field and keeps its
//! policy.
//!
//! Hidden entries are walked and links are not followed, which is the shape a
//! caller that walks a source tree wants: a dotfile is a file somebody will
//! open, and a link that points at an ancestor cannot become an endless tree.

use std::{
	path::PathBuf,
	sync::{
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
	time::Instant,
};

use ignore::{WalkBuilder, WalkState};

use crate::Crawl::{
	Entry::Struct as Entry,
	Found::Struct as Found,
	Request::Struct as Request,
};

/// Crawl `Request` under the tree's own ignore rules, asking `Fence` which
/// directory may be entered and `Visit` which entry belongs in the answer.
pub fn Each<F, V>(Request:&Request, Fence:F, Visit:V) -> Found
where
	F: Fn(&Entry) -> bool + Sync + Send,
	V: Fn(&Entry) -> bool + Sync + Send, {
	let Started = Instant::now();

	let Paths:Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

	let Scanned = AtomicUsize::new(0);

	let Root = Request.Root.clone();

	let mut Builder = WalkBuilder::new(&Request.Root);

	Builder.hidden(false).follow_links(false);

	if Request.Workers > 0 {
		Builder.threads(Request.Workers);
	}

	let Walk = Builder.build_parallel();

	// The visitor is boxed per thread and must own what it touches, so the
	// shared state is captured as a reference and only the root is cloned.
	let Shared = &Paths;

	let Counted = &Scanned;

	Walk.run(|| {
		let Root = Root.clone();

		let Paths = Shared;

		let Scanned = Counted;

		let Fence = &Fence;

		let Visit = &Visit;

		Box::new(move |Each| {
			let Each = match Each {
				Ok(Each) => Each,

				Err(_) => return WalkState::Continue,
			};

			// The root is not itself an entry, so a rule is never asked about
			// it: `Walk` starts at the root's children for the same reason.
			if Each.depth() == 0 {
				return WalkState::Continue;
			}

			let Path = Each.path();

			let Name = match Path.file_name() {
				Some(Name) => Name,

				None => return WalkState::Continue,
			};

			let Below = Path.strip_prefix(&Root).unwrap_or(Path);

			let Kind = Each.file_type();

			let IsDirectory = Kind.map(|Kind| Kind.is_dir()).unwrap_or(false);

			let IsFile = Kind.map(|Kind| Kind.is_file()).unwrap_or(false);

			let Entry = Entry::Fn(Path, Below, Name, IsDirectory, IsFile);

			Scanned.fetch_add(1, Ordering::Relaxed);

			if Visit(&Entry) {
				Paths
					.lock()
					.unwrap_or_else(|Error| Error.into_inner())
					.push(Path.to_path_buf());
			}

			match IsDirectory && !Fence(&Entry) {
				true => WalkState::Skip,

				false => WalkState::Continue,
			}
		})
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
