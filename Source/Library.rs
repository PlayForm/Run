//! Run - execute commands in every directory that matches a pattern.
//!
//! Two families, because they answer different questions:
//!
//! - `Command/` - what to run and where: the argument surface, the target walk,
//!   and the parallel or sequential execution of each command.
//! - `TUI/` - how to watch it: the ratatui dashboard, its input handling and
//!   its rendering.
//!
//! `Run.rs` is the workflow that ties the two together; this file is the crate
//! root and only declares the three modules.

#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(clippy::single_match)]
#![allow(clippy::upper_case_acronyms)]

mod Command;
mod Run;
mod TUI;

/// The main entry point of the application.
///
/// This function initializes the command structure and invokes the main
/// execution future, which handles argument parsing, path finding, and command
/// execution.
#[tokio::main]
#[allow(dead_code)]
async fn main() {
	// The `Fn` field on the returned struct holds the main async closure.
	(Run::Struct::Fn().Fn)().await
}
