//! Entry point of the `twinrun` binary.
//! Passes the arguments to the library and turns its result into the process exit code.

use std::env;
use std::io;
use std::process::ExitCode;

/// Runs the tool on the process arguments with locked standard streams.
/// The exit code tells CI whether the comparison passed.
fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let code = twinrun_cli::run(
        &arguments,
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    );
    ExitCode::from(code)
}
