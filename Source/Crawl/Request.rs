//! Request - what to crawl, and which rules decide what may be entered.

use std::path::PathBuf;

/// Which rules decide what the walk may enter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Respect {
	/// No rule but the caller's fence: every directory is entered unless the
	/// fence refuses it. This is the fast mode and the default, and it is the
	/// only mode that needs no extra dependency.
	None,
	/// The tree's own ignore files decide first (`.gitignore`, `.ignore`,
	/// `.git/info/exclude`), exactly as a ripgrep-style walk reads them, and
	/// the caller's fence decides what remains. Hidden entries are walked: a
	/// dotfile is a file the caller asked about.
	Ignore,
}

/// One crawl.
pub struct Struct {
	/// The directory the walk starts from. It is not itself an entry, so a
	/// rule is never asked about it.
	pub Root:PathBuf,
	/// How many worker threads scan. Zero means one per CPU.
	pub Workers:usize,
	/// Which rules decide what may be entered.
	pub Respect:Respect,
	/// Whether to sort and de-duplicate the recorded paths before returning.
	/// A caller that sorts its own answer can turn this off and save a pass
	/// over a large result.
	pub Sorted:bool,
}

impl Struct {
	/// A crawl of `Root` that honours no ignore file, uses one worker per CPU
	/// and returns a sorted answer.
	pub fn Fn(Root:PathBuf) -> Self {
		Self { Root, Workers:0, Respect:Respect::None, Sorted:true }
	}
}
