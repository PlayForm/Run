#[derive(Debug, Clone)]
pub enum Struct {
	ScanStarted { Root:String },
	ScanProgress { Scanned:usize, Found:usize },
	ScanFinished { Found:usize, ElapsedMs:u128 },
	JobStarted { Directory:String, Total:usize },
	Line { Directory:String, Text:String, IsStderr:bool },
	JobProgress { Directory:String, Done:usize, Total:usize, Success:bool },
	JobFinished { Directory:String, Success:bool, ElapsedMs:u128 },
	IndexLockTimeout { Directory:String },
	AllDone,
}
