use clap::{Arg, ArgAction, ArgMatches, Command as ClapCommand};

pub mod Entry;
pub mod Index;
pub mod Parallel;
pub mod Print;
pub mod Process;
pub mod Sequential;

/// Directory names excluded from the walk by default.
///
/// Mirrors the exclusion set used by the Maintain tooling (`Save`'s
/// `EXCLUDED_DIRS`): build outputs, dependency trees, caches and editor
/// metadata. Matching is case-insensitive, so `target`, `Target` and `TARGET`
/// are all pruned by the single lower-case entry.
///
/// A path entry (`public/build`) excludes that nested path only.
pub const EXCLUDED_DIRS:&[&str] = &[
	"target",
	"node_modules",
	"bower_components",
	"vendor",
	"out",
	"build",
	"builds",
	"dist",
	"public/build",
	".git",
	".idea",
	".vscode",
	".vs",
	".fleet",
	".zed",
	".history",
	".cache",
	".parcel-cache",
	".turbo",
	".vercel",
	".netlify",
	".firebase",
	".docusaurus",
	".astro",
	".svelte-kit",
	".angular",
	".expo",
	".dart_tool",
	".pub-cache",
	"__pycache__",
	".pytest_cache",
	".mypy_cache",
	".ruff_cache",
	".tox",
	".coverage",
	"coverage",
	".nyc_output",
	".venv",
	"venv",
	"env",
	".env",
	".terraform",
	".serverless",
	".gradle",
	".next",
	".nuxt",
	".nx",
	".yarn",
	".pnpm-store",
	".npm",
	"pods",
	".build",
	"deriveddata",
	".bundle",
	"tmp",
	"temp",
	".tmp",
	".temp",
	".sass-cache",
	".rpt2_cache",
	".rts2_cache_cjs",
	".rts2_cache_es",
	".rts2_cache_umd",
];

pub fn Fn() -> ArgMatches {
	ClapCommand::new("Run")
		.version(env!("CARGO_PKG_VERSION"))
		.author("Source ✍🏻 Open 👐🏻 <Source/Open@PlayForm.Cloud>")
		.about("A utility to run commands in directories matching a pattern.")
		.arg(
			Arg::new("File")
				.short('F')
				.long("File")
				.action(ArgAction::SetTrue)
				.display_order(1)
				.help("Target files directly instead of directories containing a pattern."),
		)
		.arg(
			Arg::new("Parallel")
				.short('P')
				.long("Parallel")
				.action(ArgAction::SetTrue)
				.display_order(2)
				.help("Execute commands in parallel across all found directories."),
		)
		.arg(
			Arg::new("Tui")
				.short('T')
				.long("Tui")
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
					"A space-separated list of glob patterns to exclude from the search. Defaults to the standard \
					 build, dependency, cache and editor directory set.",
				),
		)
		.arg(
			Arg::new("Pattern")
				.display_order(6)
				.value_name("PATTERN")
				.required(true)
				.help("The file or directory name that identifies a target directory."),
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
				.help("The command to execute. Can be specified multiple times."),
		)
		.get_matches()
}
