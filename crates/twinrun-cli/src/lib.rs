//! The `twinrun` command-line tool: demo data, copybook layouts and file comparison.
//! All logic lives here so tests can drive it with in-memory output; `main` only wires the process.

mod args;
mod compare;
mod demo;
mod error;
mod layout_cmd;
mod report;
mod setup;

use std::io::Write;

pub use error::{
    CliError, EXIT_DIFFERENCES, EXIT_ENVIRONMENT, EXIT_INTERNAL, EXIT_INVALID_INPUT,
    EXIT_LIMITATIONS, EXIT_PASSED,
};

/// Usage text printed by `twinrun help`.
/// Kept short; the documentation site has the full guide.
const HELP: &str = "\
twinrun: independent behavioural-equivalence verification for legacy migrations

USAGE
  twinrun demo DIR
  twinrun layout --copybook FILE [--source-format fixed|free]
  twinrun compare --copybook FILE --legacy FILE --target FILE --key FIELD[,FIELD...]
                  --codepage CP037|CP500|CP1047|CP1140 --byte-order big|little
                  [--record NAME] [--source-format fixed|free] [--key-order unicode|ebcdic]
                  [--tolerance FIELD=AMOUNT]... [--ignore FIELD]... [--select FIELD]...
                  [--output text|json] [--examples N] [--fail-on-limitations]
  twinrun version
  twinrun help

EXIT CODES
  0 passed (limitations are listed)   1 differences found
  2 limitations, with --fail-on-limitations
  3 invalid input   4 file or environment problem   5 internal error

Documentation: https://docs-twinrun.fortiqo.xyz
";

/// Runs the tool with `arguments` (without the program name) and returns the exit code.
/// Normal output goes to `out`; errors go to `err` and never include record values.
pub fn run(arguments: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    match dispatch(arguments, out) {
        Ok(code) => code,
        Err(error) => {
            writeln!(err, "{error}").ok();
            error.exit_code()
        }
    }
}

/// Parses the command line and runs the chosen command.
/// Returns the exit code for a completed command, or the error that stopped it.
fn dispatch(arguments: &[String], out: &mut dyn Write) -> Result<u8, CliError> {
    let parsed = args::parse(arguments)?;
    let write = |out: &mut dyn Write, text: &str| {
        out.write_all(text.as_bytes())
            .map_err(|error| error::environment("cannot write output", error))
    };
    match parsed.command.as_str() {
        "help" | "--help" | "-h" => write(out, HELP).map(|()| EXIT_PASSED),
        "version" | "--version" | "-V" => {
            write(out, &format!("twinrun {}\n", env!("CARGO_PKG_VERSION"))).map(|()| EXIT_PASSED)
        }
        "demo" => demo::run(&parsed, out).map(|()| EXIT_PASSED),
        "layout" => layout_cmd::run(&parsed, out).map(|()| EXIT_PASSED),
        "compare" => run_compare(&parsed, out),
        other => Err(CliError::Usage(format!("unknown command `{other}`"))),
    }
}

/// Runs `compare`, renders the report and maps its status to an exit code.
/// `--output json` selects the machine-readable rendering.
fn run_compare(parsed: &args::Parsed, out: &mut dyn Write) -> Result<u8, CliError> {
    let fail_on_limitations = parsed.flag("fail-on-limitations");
    let mut options = parsed.clone();
    options.options.remove("fail-on-limitations");
    let report = compare::run(&options)?;
    let written = match parsed.get("output").unwrap_or("text") {
        "text" => report::write_text(&report, out),
        "json" => report::write_json(&report, out),
        other => {
            return Err(CliError::Usage(format!(
                "--output must be text or json, not {other}"
            )));
        }
    };
    written.map_err(|error| error::environment("cannot write output", error))?;
    Ok(match report.status {
        compare::Status::Failed => EXIT_DIFFERENCES,
        compare::Status::PassedWithLimitations if fail_on_limitations => EXIT_LIMITATIONS,
        compare::Status::PassedWithLimitations | compare::Status::Passed => EXIT_PASSED,
    })
}
