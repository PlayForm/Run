use tokio::sync::mpsc::Sender;

use super::Process;
use crate::Command::{
	Event::Struct as Event,
	Index,
	Target::Struct as ExecutionOption,
};

/// Executes commands sequentially, one directory at a time.
///
/// All output is emitted through `Tx` as typed `Event` variants so the caller
/// (CLI printer or TUI) can render it however it likes. No I/O happens here.
pub async fn Fn(Option:ExecutionOption, Tx:Sender<Event>) {
	let TotalCommands = Option.Command.len();

	let ProcessedCommands:Vec<(String, bool)> = Option
		.Command
		.iter()
		.map(|CommandString| {
			let RequiresIndexLock = Index::Fn(CommandString);
			(CommandString.clone(), RequiresIndexLock)
		})
		.collect();

	'directories: for Directory in Option.Directory {
		let DirectoryString = Directory.to_string_lossy().to_string();
		let Started = std::time::Instant::now();

		let _ = Tx
			.send(Event::JobStarted {
				Directory:DirectoryString.clone(),
				Total:TotalCommands,
			})
			.await;

		let mut AllSuccess = true;

		for (CmdIdx, (CommandString, RequiresIndexLock)) in
			ProcessedCommands.iter().enumerate()
		{
			if CommandString.trim().is_empty() {
				continue;
			}

			if *RequiresIndexLock && !Index::Lock::Fn(&DirectoryString).await {
				let _ = Tx
					.send(Event::IndexLockTimeout {
						Directory:DirectoryString.clone(),
					})
					.await;
				continue 'directories;
			}

			let Success = match Process::Fn(
				CommandString,
				&DirectoryString,
				&DirectoryString,
				&Tx,
			)
			.await
			{
				Ok(()) => true,
				Err(Error) => {
					let _ = Tx
						.send(Event::Line {
							Directory:DirectoryString.clone(),
							Text:format!("Error: {}", Error),
							IsStderr:true,
						})
						.await;
					false
				},
			};

			if !Success {
				AllSuccess = false;
			}

			let _ = Tx
				.send(Event::JobProgress {
					Directory:DirectoryString.clone(),
					Done:CmdIdx + 1,
					Total:TotalCommands,
				})
				.await;
		}

		let _ = Tx
			.send(Event::JobFinished {
				Directory:DirectoryString.clone(),
				Success:AllSuccess,
				ElapsedMs:Started.elapsed().as_millis(),
			})
			.await;
	}

	let _ = Tx.send(Event::AllDone).await;
}
