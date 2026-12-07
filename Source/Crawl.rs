//! Crawl - the directory walk every consumer shares.
//!
//! Two engines behind one answer, because the trees differ:
//!
//! - `Walk` - the parallel queue walker: every worker takes a directory, scans
//!   it and pushes the subdirectories back. It never follows a link, never
//!   reads an ignore file, and decides nothing on its own.
//! - `Ignore` - the same answer with the tree's own rules in force
//!   (`.gitignore`, `.ignore`, `.git/info/exclude`), for a caller whose walk
//!   must agree with what the tree says about itself.
//!
//! The two callbacks are the whole policy. `Fence` is asked about a directory
//! and answers whether the walk may enter it, so a refused subtree is never
//! opened - that is the difference between a pruned walk and a filtered one.
//! `Visit` is asked about every entry that was reached and answers whether its
//! path belongs in the answer.
//!
//! Nothing here is async and nothing is generic over a runtime: a crawl is a
//! bounded, CPU-bound job, so it runs on scoped threads and returns.
//!
//! `Request.Respect` picks the engine, and the choice is the caller's: a tree
//! whose own ignore rules are the fence needs `Respect::Ignore` and the
//! `Ignore` feature; a tree that is walked whole needs `Respect::None` and
//! compiles neither. `Fn` is the entry point; the two engines are named only
//! so their own documentation has an address.

pub mod Entry;
pub mod Fence;
pub mod Found;
pub mod Request;
pub mod Walk;

#[cfg(feature = "Ignore")]
pub mod Ignore;

/// Crawl `Request` with the engine its `Respect` names.
///
/// This is the call a consumer wants: the two callbacks are the whole policy,
/// and the engine is a field on the request rather than a function name, so a
/// walk that must read a tree's ignore files and one that must not are the
/// same call with one value changed.
///
/// `Fence` is consulted only for a directory and answers whether the walk may
/// enter it. `Visit` is consulted for every entry that was reached and answers
/// whether its path belongs in the answer.
pub fn Fn<F, V>(
	Request:&self::Request::Struct,

	Fence:F,

	Visit:V,
) -> self::Found::Struct
where
	F: Fn(&self::Entry::Struct) -> bool + Sync + Send,
	V: Fn(&self::Entry::Struct) -> bool + Sync + Send, {
	match Request.Respect {
		self::Request::Respect::None => Walk::Each(Request, Fence, Visit),

		#[cfg(feature = "Ignore")]
		self::Request::Respect::Ignore => Ignore::Each(Request, Fence, Visit),

		#[cfg(not(feature = "Ignore"))]
		self::Request::Respect::Ignore => {
			panic!(
				"Request.Respect::Ignore needs the \"Ignore\" feature of prun."
			)
		},
	}
}
