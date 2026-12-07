/// The lifecycle state of one target directory's job.
#[derive(Debug, Clone, PartialEq)]
pub enum Enum {
	Running { Done:usize, Total:usize },
	Done,
	Failed,
	Timeout,
}
