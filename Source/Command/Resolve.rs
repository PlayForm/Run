//! Resolves a pattern into the directories that contain a match.
//!
//! The walk is `Crawl::Walk::Each`: the engine lives in the library so that
//! this binary and every other consumer share one walker, and this file is
//! only the policy it is given - which directory may be entered, and which
//! entry is a match.
//!
//! A match is recorded by the path that matched and mapped to its parent after
//! the walk, so the execution strategies never materialise the whole tree.

use std::{
	ffi::OsStr,
	path::PathBuf,
	sync::atomic::{AtomicUsize, Ordering},
};

use tokio::sync::mpsc::Sender;

use crate::{
	Command::{Event::Struct as Event, Option::Struct as CommandOption},
	Crawl::{self, Fence::Struct as Fence, Request::Struct as Request},
};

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

	let Exclude = Fence::Fn(&Option.Exclude);

	let Wanted = OsStr::new(&Option.Pattern);

	let Scanned = AtomicUsize::new(0);

	let Matched = AtomicUsize::new(0);

	let mut Request = Request::Fn(PathBuf::from(&Option.Root));

	// The answer is mapped to parents and sorted below, so the walk does not
	// pay for a second sort of a larger intermediate.
	Request.Sorted = false;

	let Found = Crawl::Fn(
		&Request,
		// An excluded directory is never descended into, not even when it is
		// what the user asked for: its contents are excluded by definition.
		// `-P .git` still finds `.git`, because recording is the visit's
		// decision and the fence only decides descent.
		|Entry| Exclude.Enter(Entry),
		|Entry| {
			let Count = Scanned.fetch_add(1, Ordering::Relaxed) + 1;

			if Count.is_multiple_of(PROGRESS_STEP) {
				let _ = Tx.try_send(Event::ScanProgress {
					Scanned:Count,
					Found:Matched.load(Ordering::Relaxed),
				});
			}

			let Match = Entry.Name == Wanted && (!Option.File || Entry.File);

			if Match {
				Matched.fetch_add(1, Ordering::Relaxed);
			}

			Match
		},
	);

	let mut Targets:Vec<PathBuf> = Vec::with_capacity(Found.Paths.len());

	for Each in Found.Paths {
		match Each.parent() {
			Some(Parent) => Targets.push(Parent.to_path_buf()),

			None => {},
		}
	}

	Targets.sort();
	Targets.dedup();

	let _ = Tx.try_send(Event::ScanFinished {
		Found:Targets.len(),
		ElapsedMs:Found.Elapsed.as_millis(),
	});

	Targets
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
