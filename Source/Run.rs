use tokio::sync::mpsc;

/// The main command configuration struct that holds the execution logic.
///
/// This struct's primary role is to create and hold a boxed closure (`Fn`) that
/// encapsulates the entire application workflow.
pub struct Struct {
	pub Separator:crate::Command::Option::Separator,
	pub Fn: Box<
		dyn Fn() -> std::pin::Pin<
				Box<dyn futures::Future<Output = ()> + Send + 'static>,
			> + Send
			+ 'static,
	>,
}

impl Struct {
	/// Constructs the command struct and its main execution closure.
	///
	/// The returned `Fn` closure, when called, handles everything from parsing
	/// CLI arguments to selecting the parallel or sequential execution
	/// strategy.
	///
	/// The event channel is created *before* the filesystem walk, and the
	/// consumer (CLI printer or TUI) is started before the walk runs, so scan
	/// progress on a large repository is reported instead of staying silent
	/// until the first command finishes.
	pub fn Fn() -> Self {
		Self {
			Separator:std::path::MAIN_SEPARATOR,
			Fn:Box::new(|| {
				Box::pin(async move {
					// This initialization pattern allows `Option::Fn` to access
					// the `Separator` from the `options_config` while still
					// using the static `ARGS` for CLI parsing.
					let OptionsConfig = Self::Fn();
					let CommandLineOptions =
						crate::Command::Option::Struct::Fn(OptionsConfig);
					let IsTUI = CommandLineOptions.TUI;
					let IsParallel = CommandLineOptions.Parallel;

					let (Tx, Rx) =
						mpsc::channel::<crate::Command::Event::Struct>(256);

					// Scanning and execution share one future so the walk can
					// report its progress through `Tx`; the channel capacity is
					// only a buffer, and scan events are sent with `try_send`,
					// so an unconsumed channel can never block the walk.
					let Run = async move {
						let TargetDirectories = crate::Command::Resolve::Fn(
							&CommandLineOptions,
							&Tx,
						);
						let ExecutionOptions =
							crate::Command::Target::Struct::Fn(
								&CommandLineOptions,
								TargetDirectories,
							);

						if IsParallel {
							crate::Command::Execute::Parallel::Fn(
								ExecutionOptions,
								Tx,
							)
							.await
						} else {
							crate::Command::Execute::Sequential::Fn(
								ExecutionOptions,
								Tx,
							)
							.await
						}
					};

					if IsTUI {
						tokio::spawn(Run);
						crate::TUI::Fn(Rx).await;
					} else {
						let PrintTask =
							tokio::spawn(crate::Command::Print::Fn(Rx));

						Run.await;

						PrintTask.await.ok();
					}
				})
			}),
		}
	}
}
