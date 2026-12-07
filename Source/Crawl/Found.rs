//! Found - what one crawl produced.

use std::{path::PathBuf, time::Duration};

/// The answer of one crawl.
pub struct Struct {
	/// The recorded paths, sorted and de-duplicated when the request asked.
	pub Paths:Vec<PathBuf>,
	/// How many entries the walk examined, recorded or not.
	pub Scanned:usize,
	/// How long the walk took, from the first `read_dir` to the last.
	pub Elapsed:Duration,
}
