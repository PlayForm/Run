//! The command family: parse the argument surface, resolve the target
//! directories, then execute the command list in each of them.
//!
//! This file is the entry answer - the clap definition that turns process
//! arguments into `ArgMatches`. Its children are:
//!
//! - `Option` - the parsed options (`struct Struct`).
//! - `Exclusion` - the default directory-exclusion vocabulary (`const Const`).
//! - `Resolve` - the parallel walk that turns a pattern into target directories
//!   (`fn Fn`).
//! - `Target` - the resolved target set handed to an execution strategy.
//! - `Index` - whether a command writes the Git index, and its `Lock` guard.
//! - `GPG` - whether a command needs the signing mutex, and its `Git` probe.
//! - `Execute` - the two strategies (`Parallel`, `Sequential`) over a shared
//!   `Process` runner.
//! - `Print` - the non-TUI event printer.
//! - `Event` - the event stream shared with the TUI (`enum Struct`).

use clap::{Arg, ArgAction, ArgMatches, Command as ClapCommand};

pub mod Event;
pub mod Exclusion;
pub mod Execute {
	pub mod Parallel;
	pub mod Process;
	pub mod Sequential;
}
pub mod GPG;
pub mod Index;
pub mod Option;
pub mod Print;
pub mod Resolve;
pub mod Target;

pub fn Fn() -> ArgMatches {
	ClapCommand::new(crate::NAME)
		.version(env!("CARGO_PKG_VERSION"))
		.author("Source ✍🏻 Open 👐🏻 <Source/Open@PlayForm.Cloud>")
		.about("A utility to run commands in directories matching a pattern.")
		.arg(
			Arg::new("File")
				.short('F')
				.long("File")
				.action(ArgAction::SetTrue)
				.display_order(1)
				.help(
					"Target files directly instead of directories containing \
					 a pattern.",
				),
		)
		.arg(
			Arg::new("Parallel")
				.short('P')
				.long("Parallel")
				.action(ArgAction::SetTrue)
				.display_order(2)
				.help(
					"Execute commands in parallel across all found \
					 directories.",
				),
		)
		.arg(
			Arg::new("TUI")
				.short('T')
				.long("TUI")
				.action(ArgAction::SetTrue)
				.display_order(3)
				.help("Launch the interactive TUI panel dashboard."),
		)
		.arg(
			Arg::new("Root")
				.short('R')
				.long("Root")
				.display_order(4)
				.value_name("DIRECTORY")
				.help("The root directory to start the search from.")
				.default_value("."),
		)
		.arg(
			Arg::new("Exclude")
				.short('E')
				.long("Exclude")
				.action(ArgAction::Append)
				.display_order(5)
				.value_name("PATTERNS")
				.help(
					"A space-separated list of glob patterns to exclude from \
					 the search. Defaults to the standard build, dependency, \
					 cache and editor directory set.",
				),
		)
		.arg(
			Arg::new("Pattern")
				.display_order(6)
				.value_name("PATTERN")
				.required(true)
				.help(
					"The file or directory name that identifies a target \
					 directory.",
				),
		)
		.arg(
			Arg::new("Command")
				.short('C')
				.long("Command")
				.action(ArgAction::Append)
				.display_order(7)
				.value_name("COMMAND")
				.required(true)
				.allow_hyphen_values(true)
				.help(
					"The command to execute. Can be specified multiple times.",
				),
		)
		.get_matches()
}
