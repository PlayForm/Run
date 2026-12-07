use std::io::{self, Write};

use tokio::sync::mpsc::Receiver;

use crate::Command::Event::Struct as Event;

/// Renders the event stream for the non-TUI mode.
///
/// Command output goes to stdout; progress and diagnostics go to stderr, so
/// `Run ... -C 'cat File' > Out` still yields only the command output. Progress
/// is printed while the tree is being walked, so a slow scan on a large
/// repository reports what it is doing instead of staying silent until the
/// first command finishes.
pub async fn Fn(mut Rx:Receiver<Event>) {
	while let Some(Ev) = Rx.recv().await {
		match Ev {
			Event::ScanStarted { Root } => {
				Line(&format!("Scanning '{}' ...", Root), true)
			},
			Event::ScanProgress { Scanned, Found } => {
				Line(
					&format!(
						"  {} entries scanned, {} target(s) found",
						Scanned, Found
					),
					true,
				)
			},
			Event::ScanFinished { Found, ElapsedMs } => {
				Line(
					&format!(
						"Found {} target(s) in {}",
						Found,
						Seconds(ElapsedMs)
					),
					true,
				)
			},
			Event::JobStarted { Directory, Total } => {
				Line(&format!("→ {} ({} command(s))", Directory, Total), true)
			},
			Event::Line { Text, IsStderr, .. } => Line(&Text, IsStderr),
			Event::JobProgress { .. } | Event::AllDone => {},
			Event::JobFinished { Directory, Success, ElapsedMs } => {
				if Success {
					Line(
						&format!("✓ {} ({})", Directory, Seconds(ElapsedMs)),
						true,
					)
				} else {
					Line(
						&format!(
							"✗ Failed: {} ({})",
							Directory,
							Seconds(ElapsedMs)
						),
						true,
					)
				}
			},
			Event::IndexLockTimeout { Directory } => {
				Line(
					&format!(
						"Skipping '{}': git index lock timed out.",
						Directory
					),
					true,
				)
			},
		}
	}
}

/// Formats milliseconds as a fixed three-decimal second count.
fn Seconds(ElapsedMs:u128) -> String {
	format!("{}.{:03}s", ElapsedMs / 1_000, ElapsedMs % 1_000)
}

/// Writes one line to stdout or stderr and flushes it immediately.
fn Line(Text:&str, IsStderr:bool) {
	if IsStderr {
		let mut Stderr = io::stderr();
		let _ = writeln!(Stderr, "{}", Text);
		let _ = Stderr.flush();
	} else {
		let mut Stdout = io::stdout();
		let _ = writeln!(Stdout, "{}", Text);
		let _ = Stdout.flush();
	}
}
