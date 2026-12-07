//! Entry - one entry the walk reached, borrowed for one callback.
//!
//! The fields are what a policy needs and nothing more: the path on disk, the
//! path below the walk's root, the file name, and the two answers a rule may
//! depend on. `Directory` says whether the entry can be fenced; `File` says
//! whether it is a regular file, which a symlink is not.

use std::{ffi::OsStr, path::Path};

/// One entry the walk reached.
pub struct Struct<'A> {
	/// The path on disk, as the walk spelled it.
	pub Path:&'A Path,
	/// The path below the walk's root, for a rule written relative to it.
	pub Relative:&'A Path,
	/// The file name alone, for a rule written against a name.
	pub Name:&'A OsStr,
	/// Whether the entry is a directory, and so can be fenced.
	pub Directory:bool,
	/// Whether the entry is a regular file, and so is not a link.
	pub File:bool,
}

impl<'A> Struct<'A> {
	/// The entry `Path` reached at `Relative` under the walk's root.
	pub fn Fn(
		Path:&'A Path,

		Relative:&'A Path,

		Name:&'A OsStr,

		Directory:bool,

		File:bool,
	) -> Self {
		Self { Path, Relative, Name, Directory, File }
	}
}
