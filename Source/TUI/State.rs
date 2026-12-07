use std::collections::HashMap;

use super::Directory::Struct as DirectoryState;

/// The dashboard's whole state.
pub struct Struct {
	pub Order:Vec<String>,
	pub Map:HashMap<String, DirectoryState>,
	pub Selected:usize,
	pub Done:bool,
	pub Tick:usize,
	pub ForceQuit:bool,
	/// Filesystem entries scanned so far while resolving the target
	/// directories.
	pub ScanScanned:usize,
	/// Target directories found so far.
	pub ScanFound:usize,
	/// Whether the initial walk has finished.
	pub ScanFinished:bool,
}

impl Struct {
	pub fn new() -> Self {
		Self {
			Order:Vec::new(),
			Map:HashMap::new(),
			Selected:0,
			Done:false,
			Tick:0,
			ForceQuit:false,
			ScanScanned:0,
			ScanFound:0,
			ScanFinished:false,
		}
	}

	pub fn selected_directory(&self) -> Option<&str> {
		self.Order.get(self.Selected).map(String::as_str)
	}

	pub fn select_up(&mut self) {
		if self.Selected > 0 {
			self.Selected -= 1;
		}
	}

	pub fn select_down(&mut self) {
		if self.Selected + 1 < self.Order.len() {
			self.Selected += 1;
		}
	}

	pub fn scroll_up(&mut self) {
		match self.selected_directory().map(str::to_owned) {
			Some(Key) => {
				match self.Map.get_mut(&Key) {
					Some(Panel) => {
						Panel.AutoScroll = false;
						Panel.Scroll = Panel.Scroll.saturating_sub(3);
					},
					None => {},
				}
			},
			None => {},
		}
	}

	pub fn scroll_down(&mut self) {
		match self.selected_directory().map(str::to_owned) {
			Some(Key) => {
				match self.Map.get_mut(&Key) {
					Some(Panel) => {
						let Max = Panel.Lines.len().saturating_sub(1);
						Panel.Scroll = (Panel.Scroll + 3).min(Max);

						if Panel.Scroll >= Max {
							Panel.AutoScroll = true;
						}
					},
					None => {},
				}
			},
			None => {},
		}
	}

	pub fn toggle_autoscroll(&mut self) {
		match self.selected_directory().map(str::to_owned) {
			Some(Key) => {
				match self.Map.get_mut(&Key) {
					Some(Panel) => Panel.AutoScroll = !Panel.AutoScroll,
					None => {},
				}
			},
			None => {},
		}
	}

	pub fn click_row(&mut self, Row:usize) {
		if Row < self.Order.len() {
			self.Selected = Row;
		}
	}
}
