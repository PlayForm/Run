use std::path::PathBuf;

use crate::Command::Option::{
	Command,
	Parallel,
	Pattern,
	Separator,
	Struct as CommandOption,
};

/// A type alias for a list of resolved target directories.
pub type Type = Vec<PathBuf>;

/// A struct that holds all necessary information for an execution strategy.
///
/// This struct is created after the initial file system walk and contains the
/// finalized list of target directories and commands to be processed.
pub struct Struct {
	/// The list of user-provided commands to execute.
	pub Command:Command,
	/// The list of target directories resolved by the walk.
	pub Directory:Type,
	/// A flag indicating whether execution should be parallel.
	#[allow(dead_code)]
	pub Parallel:Parallel,
	/// The pattern that was matched to resolve `Entry`.
	#[allow(dead_code)]
	pub Pattern:Pattern,
	/// The OS-specific path separator character.
	#[allow(dead_code)]
	pub Separator:Separator,
}

impl Struct {
	/// Creates a new `Struct` instance from the command-line options and the
	/// target directories produced by the walk.
	pub fn Fn(Option:&CommandOption, Directory:Type) -> Self {
		Self {
			Command:Option.Command.clone(),
			Directory,
			Parallel:Option.Parallel,
			Pattern:Option.Pattern.clone(),
			Separator:Option.Separator,
		}
	}
}
