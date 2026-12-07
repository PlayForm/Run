use std::{io, process::Stdio};

use tokio::{
	io::{AsyncBufReadExt, AsyncRead, BufReader},
	process::Command as TokioCommand,
	sync::mpsc::Sender,
};

use crate::Command::Event::Struct as Event;

/// Executes a command asynchronously in a specified directory via `sh -c`,
/// streaming both output pipes into `Tx` as the lines arrive.
///
/// A shell is used so that `~`, `$HOME`, pipes, redirects and other shell
/// features work.
///
/// stdout and stderr are drained *concurrently*. Reading one pipe to end of
/// file before touching the other deadlocks as soon as the child fills the
/// unread pipe buffer, which is exactly what a chatty command (`git add .` on a
/// large tree emitting one warning per file) does.
///
/// # Arguments
///
/// * `CommandString`: The full command string as provided by the user.
/// * `EntryDirectory`: The working directory in which to execute the command.
/// * `Directory`: The label attached to every emitted `Event::Line`.
/// * `Tx`: The event channel the output is streamed into.
///
/// # Returns
///
/// `Ok(())` when the command exits successfully, an `io::Error` otherwise.
/// Output is never returned in the error: it has already been streamed.
pub async fn Fn(
	CommandString:&str,
	EntryDirectory:&str,
	Directory:&str,
	Tx:&Sender<Event>,
) -> io::Result<()> {
	let Trimmed = CommandString.trim();

	if Trimmed.is_empty() {
		return Err(io::Error::new(
			io::ErrorKind::InvalidInput,
			"Empty command provided",
		));
	}

	let mut Child = TokioCommand::new("sh")
		.args(["-c", Trimmed])
		.current_dir(EntryDirectory)
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()?;

	let Stdout = Child.stdout.take().expect("stdout is piped");
	let Stderr = Child.stderr.take().expect("stderr is piped");

	let (StdoutResult, StderrResult) = tokio::join!(
		Stream(Stdout, Directory, Tx.clone(), false),
		Stream(Stderr, Directory, Tx.clone(), true),
	);

	StdoutResult?;
	StderrResult?;

	let Status = Child.wait().await?;

	if !Status.success() {
		return Err(io::Error::other(format!("Command failed with {Status}")));
	}

	Ok(())
}

/// Reads one pipe line by line and forwards every non-blank line as an event.
async fn Stream<Reader>(
	Reader:Reader,
	Directory:&str,
	Tx:Sender<Event>,
	IsStderr:bool,
) -> io::Result<()>
where
	Reader: AsyncRead + Unpin, {
	let mut Lines = BufReader::new(Reader).lines();

	loop {
		match Lines.next_line().await {
			Ok(Some(Line)) => {
				if Line.trim().is_empty() {
					continue;
				}

				if Tx
					.send(Event::Line {
						Directory:Directory.to_owned(),
						Text:Line,
						IsStderr,
					})
					.await
					.is_err()
				{
					// The consumer is gone; draining further would only block.
					return Ok(());
				}
			},
			Ok(None) => return Ok(()),
			Err(Error) => return Err(Error),
		}
	}
}
