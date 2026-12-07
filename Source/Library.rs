//! InnKeeper - execute commands in every directory that matches a pattern.
//!
//! Three families, because they answer different questions:
//!
//! - `Crawl/` - the walk itself: what a tree contains, and the two callbacks
//!   that decide which directory is entered and which entry is recorded. It is
//!   the only family a library consumer needs, and it compiles without the
//!   other two.
//! - `Command/` - what to run and where: the argument surface, the target walk,
//!   and the parallel or sequential execution of each command.
//! - `TUI/` - how to watch it: the ratatui dashboard, its input handling and
//!   its rendering.
//!
//! `Run.rs` is the workflow that ties the last two together; this file is the
//! crate root and declares the modules.
//!
//! The `Binary` feature carries the command runner, its printer and the TUI. A
//! consumer that only wants the walk turns it off and compiles none of that;
//! the `Ignore` feature adds the walk mode that reads a tree's own ignore
//! files. Neither is required by `Crawl` itself.

#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(clippy::single_match)]
#![allow(clippy::upper_case_acronyms)]

pub mod Crawl;

/// The name this build reports on its command line.
///
/// It is deliberately not derived from the package name: the binary is
/// spelled `InnKeeper` while the crate is `innkeeper`, and the help text is
/// about the command a person types, not about the package they depend on.
pub const NAME:&str = "InnKeeper";

#[cfg(feature = "Binary")]
mod Command;

#[cfg(feature = "Binary")]
mod Run;

#[cfg(feature = "Binary")]
mod TUI;

/// The main entry point of the application.
///
/// This function initializes the command structure and invokes the main
/// execution future, which handles argument parsing, path finding, and command
/// execution.
#[cfg(feature = "Binary")]
#[tokio::main]
#[allow(dead_code)]
async fn main() {
	// The `Fn` field on the returned struct holds the main async closure.
	(Run::Struct::Fn().Fn)().await
}
