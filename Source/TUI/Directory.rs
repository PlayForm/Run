use super::Status::Enum as Status;

/// The dashboard state of one target directory's job.
#[derive(Debug, Clone)]
pub struct Struct {
	pub Status:Status,
	pub Lines:Vec<(String, bool)>,
	pub AutoScroll:bool,
	pub Scroll:usize,
}

impl Struct {
	pub fn new(Total:usize) -> Self {
		Self {
			Status:Status::Running { Done:0, Total },
			Lines:Vec::new(),
			AutoScroll:true,
			Scroll:0,
		}
	}
}
