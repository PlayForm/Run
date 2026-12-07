//! The dashboard family: one event loop over the command event stream.
//!
//! This file is the entry answer - the loop that drains events, draws a frame
//! and reads input. Its children are:
//!
//! - `State` - the dashboard's whole state (`struct Struct`).
//! - `Status` - the lifecycle of one directory's job (`enum Enum`).
//! - `Directory` - the per-directory panel state (`struct Struct`).
//! - `Spinner` - the animation frames (`const Const`).
//! - `Input` - key and mouse handling.
//! - `Render` - the ratatui drawing.

pub mod Directory;
pub mod Input;
pub mod Render;
pub mod Spinner;
pub mod State;
pub mod Status;

use std::{io::stdout, time::Duration};

use crossterm::{
	event::{self, DisableMouseCapture, EnableMouseCapture},
	execute,
	terminal::{
		EnterAlternateScreen,
		LeaveAlternateScreen,
		disable_raw_mode,
		enable_raw_mode,
	},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use tokio::sync::mpsc::Receiver;

use crate::Command::Event::Struct as Event;
use self::{Directory::Struct as DirectoryState, State::Struct as AppState};

struct TerminalGuard;

impl Drop for TerminalGuard {
	fn drop(&mut self) {
		let _ = disable_raw_mode();
		let _ = execute!(stdout(), LeaveAlternateScreen, DisableMouseCapture);
	}
}

pub async fn Fn(mut Rx:Receiver<Event>) {
	enable_raw_mode().expect("Failed to enable raw mode");
	execute!(stdout(), EnterAlternateScreen, EnableMouseCapture)
		.expect("Failed to enter alternate screen");

	let _Guard = TerminalGuard;

	let Backend = CrosstermBackend::new(stdout());
	let mut Term = Terminal::new(Backend).expect("Failed to create terminal");

	let mut State = AppState::new();
	let TickRate = Duration::from_millis(100);

	loop {
		loop {
			match Rx.try_recv() {
				Ok(Event::ScanStarted { .. }) => {},
				Ok(Event::ScanProgress { Scanned, Found }) => {
					State.ScanScanned = Scanned;
					State.ScanFound = Found;
				},
				Ok(Event::ScanFinished { Found, .. }) => {
					State.ScanFinished = true;
					State.ScanFound = Found;
				},
				Ok(Event::JobStarted { Directory, Total }) => {
					if !State.Map.contains_key(&Directory) {
						State.Order.push(Directory.clone());
						State.Map.insert(
							Directory.clone(),
							DirectoryState::new(Total),
						);
					}
				},
				Ok(Event::Line { Directory, Text, IsStderr }) => {
					match State.Map.get_mut(&Directory) {
						Some(DS) => {
							DS.Lines.push((Text, IsStderr));

							if DS.AutoScroll {
								DS.Scroll = DS.Lines.len().saturating_sub(1);
							}
						},
						None => {},
					}
				},
				Ok(Event::JobProgress { Directory, Done, Total, .. }) => {
					match State.Map.get_mut(&Directory) {
						Some(DS) => {
							DS.Status = Status::Enum::Running { Done, Total }
						},
						None => {},
					}
				},
				Ok(Event::JobFinished { Directory, Success, .. }) => {
					match State.Map.get_mut(&Directory) {
						Some(DS) => {
							DS.Status = if Success {
								Status::Enum::Done
							} else {
								Status::Enum::Failed
							};
						},
						None => {},
					}
				},
				Ok(Event::IndexLockTimeout { Directory }) => {
					match State.Map.get_mut(&Directory) {
						Some(DS) => {
							DS.Status = Status::Enum::Timeout;
							DS.Lines.push((
								"⚠  git index lock timed out".to_owned(),
								true,
							));
						},
						None => {},
					}
				},
				Ok(Event::AllDone) => {
					State.Done = true;
				},
				Err(_) => break,
			}
		}

		Term.draw(|Frame| Render::Fn(Frame, &State))
			.expect("Failed to draw frame");

		if event::poll(TickRate).unwrap_or(false) {
			match event::read() {
				Ok(Ev) => {
					if Input::Fn(&mut State, Ev) {
						break;
					}
				},
				Err(_) => {},
			}
		}

		State.Tick = State.Tick.wrapping_add(1);

		if State.ForceQuit {
			break;
		}
	}
}
