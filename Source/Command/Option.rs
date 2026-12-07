use clap::ArgMatches;
use once_cell::sync::Lazy;

use crate::{
	Fn::Binary::Command::{EXCLUDED_DIRS, Fn as ParseClap},
	Struct::Binary::Command::Struct as CommandStruct,
};

/// A type alias for a list of command strings.
pub type Command = Vec<String>;
/// A type alias for the boolean `Parallel` flag.
pub type Parallel = bool;
/// A type alias for the `Pattern` string.
pub type Pattern = String;
/// A type alias for the path separator character.
pub type Separator = char;

/// Caches the parsed command-line arguments in a thread-safe, static variable.
///
/// This ensures that `clap` argument parsing logic is executed only once,
/// no matter how many times the configuration is accessed.
static ARGS:Lazy<ArgMatches> = Lazy::new(ParseClap);

/// A struct that holds the raw, parsed options from the command line.
pub struct Struct {
	pub Command:Command,
	pub Exclude:Vec<String>,
	pub File:bool,
	pub Parallel:Parallel,
	pub Pattern:Pattern,
	pub Root:String,
	pub Separator:Separator,
	pub Tui:bool,
}

impl Struct {
	/// Creates a new `Struct` instance from the statically parsed `clap`
	/// arguments.
	pub fn Fn(_Option:CommandStruct) -> Self {
		Self {
			File:ARGS.get_flag("File"),
			Parallel:ARGS.get_flag("Parallel"),
			Tui:ARGS.get_flag("Tui"),
			Root:ARGS.get_one::<String>("Root").expect("Root argument is required.").to_owned(),
			Exclude:{
				let Patterns:Vec<String> = ARGS
					.get_many::<String>("Exclude")
					.unwrap_or_default()
					.flat_map(|Value| Value.split_whitespace())
					.map(String::from)
					.collect();

				if Patterns.is_empty() { DefaultExclude() } else { Patterns }
			},
			Pattern:ARGS
				.get_one::<String>("Pattern")
				.expect("Pattern argument is required.")
				.to_owned(),
			Command:ARGS
				.get_many::<String>("Command")
				.expect("Command argument is required.")
				.cloned()
				.collect(),
			// The separator is passed through from the initial config.
			Separator:_Option.Separator,
		}
	}
}

/// Builds the default exclusion patterns from `EXCLUDED_DIRS`.
///
/// Each name becomes `**/<name>/**/*`, the same shape a user would pass to
/// `-E`. The walker adds the directory form itself, so the subtree is pruned at
/// the directory rather than one level inside it.
fn DefaultExclude() -> Vec<String> {
	EXCLUDED_DIRS.iter().map(|Name| format!("**/{}/**/*", Name)).collect()
}
