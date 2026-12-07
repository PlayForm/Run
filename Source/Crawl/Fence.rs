//! Fence - the pattern fence, and the rule that makes it prune at the
//! directory rather than one level inside it.
//!
//! A pattern such as `**/node_modules/**/*` matches the *contents* of
//! `node_modules` but not `node_modules` itself, so a walker that filters on
//! entry paths still descends one level into every excluded directory. Adding
//! the stripped form (`**/node_modules`) makes the entry itself match, so the
//! subtree is refused before it is ever opened.
//!
//! Matching is case-insensitive. The same tree is spelled `target`, `Target`
//! and `TARGET` depending on the tool that made it, and an exclusion list that
//! only knows one spelling leaves the others to be walked.

use globset::{Glob, GlobSet, GlobSetBuilder};

use crate::Crawl::Entry::Struct as Entry;

/// A set of glob patterns; an entry that matches any of them is refused.
pub struct Struct {
	Set:GlobSet,
}

impl Struct {
	/// Compile `Patterns`, adding the directory form of each.
	pub fn Fn(Patterns:&[String]) -> Self {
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

		Self { Set:Builder.build().expect("Failed to build glob set.") }
	}

	/// Whether the walk may enter `Entry`.
	pub fn Enter(&self, Entry:&Entry) -> bool { !self.Set.is_match(Entry.Path) }
}

/// Compiles one exclusion pattern, matched case-insensitively.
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
	use std::path::Path;

	use super::Struct;
	use crate::Crawl::Entry::Struct as Entry;

	/// Whether the fence refuses a path.
	fn Refused(Patterns:&[&str], Path:&str) -> bool {
		let Owned:Vec<String> =
			Patterns.iter().map(|Each| Each.to_string()).collect();

		let Fence = Struct::Fn(&Owned);

		let At = Path::new(Path);

		!Fence.Enter(&Entry::Fn(At, At, At.as_os_str(), true, false))
	}

	#[test]
	fn Refuses_The_Directory_Itself() {
		assert!(Refused(&["**/node_modules/**/*"], "A/node_modules"));
	}

	#[test]
	fn Refuses_Contents_Of_The_Directory() {
		assert!(Refused(
			&["**/node_modules/**/*"],
			"A/node_modules/Package/index.js"
		));
	}

	#[test]
	fn Refuses_Every_Case_Variant() {
		for Name in ["target", "Target", "TARGET"] {
			assert!(Refused(&["**/target/**/*"], &format!("A/{}", Name)));
		}
	}

	#[test]
	fn Keeps_An_Unrelated_Path() {
		assert!(!Refused(&["**/node_modules/**/*"], "A/Source/main.rs"));
	}
}
