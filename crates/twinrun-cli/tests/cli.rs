//! End-to-end tests of the `twinrun` command through its library entry point.
//! Each test works in its own temporary directory with files the demo command writes.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use twinrun_cli::{
    EXIT_DIFFERENCES, EXIT_ENVIRONMENT, EXIT_INVALID_INPUT, EXIT_LIMITATIONS, EXIT_PASSED, run,
};

/// Result type for tests, so helpers can fail with `?` instead of panicking.
/// Any error fails the test with its message.
type TestResult<T = ()> = Result<T, Box<dyn Error>>;

/// Output of one run: exit code, standard output and standard error.
/// Captured in memory so tests can assert on all three.
struct Outcome {
    /// Process exit code.
    code: u8,
    /// Everything written to standard output.
    out: String,
    /// Everything written to standard error.
    err: String,
}

/// Runs the tool with `arguments` and captures its output.
/// Mirrors what the binary does with real streams.
fn twinrun(arguments: &[&str]) -> TestResult<Outcome> {
    let arguments: Vec<String> = arguments
        .iter()
        .map(|argument| (*argument).to_owned())
        .collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&arguments, &mut out, &mut err);
    Ok(Outcome {
        code,
        out: String::from_utf8(out)?,
        err: String::from_utf8(err)?,
    })
}

/// Creates a fresh temporary directory for one test and fills it with demo files.
/// The name includes the process id so parallel test runs do not collide.
fn demo(name: &str) -> TestResult<PathBuf> {
    let directory = std::env::temp_dir().join(format!("twinrun-cli-{}-{name}", std::process::id()));
    if directory.exists() {
        fs::remove_dir_all(&directory)?;
    }
    let outcome = twinrun(&["demo", directory.to_str().ok_or("path is not UTF-8")?])?;
    assert_eq!(outcome.code, EXIT_PASSED, "{}", outcome.err);
    Ok(directory)
}

/// Builds the `compare` arguments for the demo files, followed by `extra`.
/// `target` chooses which demo file plays the target.
fn compare_args(directory: &Path, target: &str, extra: &[&str]) -> TestResult<Vec<String>> {
    let path = |file: &str| -> TestResult<String> {
        Ok(directory
            .join(file)
            .to_str()
            .ok_or("path is not UTF-8")?
            .to_owned())
    };
    let mut arguments = vec![
        "compare".to_owned(),
        "--copybook".to_owned(),
        path("ACCOUNT.cpy")?,
        "--legacy".to_owned(),
        path("legacy.dat")?,
        "--target".to_owned(),
        path(target)?,
        "--key".to_owned(),
        "ACCT-ID".to_owned(),
        "--codepage".to_owned(),
        "CP037".to_owned(),
        "--byte-order".to_owned(),
        "big".to_owned(),
        "--ignore".to_owned(),
        "RUN-STAMP".to_owned(),
    ];
    arguments.extend(extra.iter().map(|argument| (*argument).to_owned()));
    Ok(arguments)
}

/// Runs `compare` on the demo files.
/// Returns the captured outcome.
fn compare(directory: &Path, target: &str, extra: &[&str]) -> TestResult<Outcome> {
    let arguments = compare_args(directory, target, extra)?;
    let borrowed: Vec<&str> = arguments.iter().map(String::as_str).collect();
    twinrun(&borrowed)
}

/// Guards INT-001: help and version work and exit successfully.
/// Help lists every command and the exit codes.
#[test]
fn help_and_version() -> TestResult {
    let help = twinrun(&["help"])?;
    assert_eq!(help.code, EXIT_PASSED);
    for word in ["demo", "layout", "compare", "EXIT CODES"] {
        assert!(help.out.contains(word), "{word}");
    }
    let version = twinrun(&["--version"])?;
    assert_eq!(
        version.out,
        format!("twinrun {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(twinrun(&[])?.code, EXIT_PASSED);
    Ok(())
}

/// Guards INT-001: the demo writes its files and never overwrites existing ones.
/// A second demo into the same directory fails with an environment error.
#[test]
fn demo_writes_files_once() -> TestResult {
    let directory = demo("demo-once")?;
    for file in ["ACCOUNT.cpy", "legacy.dat", "target.dat"] {
        assert!(directory.join(file).is_file(), "{file}");
    }
    assert_eq!(fs::metadata(directory.join("legacy.dat"))?.len(), 33_000);
    let again = twinrun(&["demo", directory.to_str().ok_or("path is not UTF-8")?])?;
    assert_eq!(again.code, EXIT_ENVIRONMENT);
    assert!(again.err.contains("must not exist yet"), "{}", again.err);
    Ok(())
}

/// Guards UXI-005: the layout command shows every field's offset, size and type.
/// Lets a user check the copybook before comparing.
#[test]
fn layout_shows_fields() -> TestResult {
    let directory = demo("layout")?;
    let copybook = directory.join("ACCOUNT.cpy");
    let outcome = twinrun(&[
        "layout",
        "--copybook",
        copybook.to_str().ok_or("path is not UTF-8")?,
    ])?;
    assert_eq!(outcome.code, EXIT_PASSED, "{}", outcome.err);
    assert!(
        outcome.out.starts_with("ACCOUNT-REC  33 bytes"),
        "{}",
        outcome.out
    );
    assert!(
        outcome
            .out
            .contains("     19      5          05      BALANCE"),
        "{}",
        outcome.out
    );
    assert!(
        outcome.out.contains("number S9(7)V9(2) COMP-3"),
        "{}",
        outcome.out
    );
    Ok(())
}

/// Guards GAT-002: differences make the run fail with exit code 1 and five clusters.
/// The text report lists clusters, limitations and the result line.
#[test]
fn differences_fail_the_run() -> TestResult {
    let directory = demo("differences")?;
    let outcome = compare(&directory, "target.dat", &[])?;
    assert_eq!(outcome.code, EXIT_DIFFERENCES, "{}", outcome.err);
    for expected in [
        "Clusters (5):",
        "BALANCE: one unit in the last decimal place, target lower",
        "RATE: target magnitude 2 decimal places higher",
        "CUST-NAME: differs only in letter case",
        "records missing from the target  [58]",
        "STATUS-CODE: blank on the target side",
        "ignored by rule and not compared: RUN-STAMP",
        "Result: failed (5 clusters, 398 differences)",
    ] {
        assert!(
            outcome.out.contains(expected),
            "missing {expected:?} in\n{}",
            outcome.out
        );
    }
    Ok(())
}

/// Guards INT-007: the JSON report is machine-readable and carries decimals as strings.
/// Status, counts, limitations and clusters with examples are all present.
#[test]
fn json_report() -> TestResult {
    let directory = demo("json")?;
    let outcome = compare(
        &directory,
        "target.dat",
        &["--output", "json", "--examples", "1"],
    )?;
    assert_eq!(outcome.code, EXIT_DIFFERENCES, "{}", outcome.err);
    let json = outcome.out.trim_end();
    assert!(json.starts_with("{\"tool\":\"twinrun\""), "{json}");
    for expected in [
        "\"status\":\"failed\"",
        "\"missing\":58",
        "\"pattern\":\"last-place\"",
        "\"field\":\"BALANCE\"",
        "\"legacy\":{\"number\":\"-49445.67\"}",
        "\"target\":{\"number\":\"-49445.68\"}",
    ] {
        assert!(json.contains(expected), "missing {expected} in {json}");
    }
    assert_eq!(json.matches("\"examples\":[{").count(), 5);
    Ok(())
}

/// Guards UXI-008: identical files pass with limitations, never with an unqualified pass.
/// `--fail-on-limitations` turns that into exit code 2 for strict gates.
#[test]
fn identical_files_pass_with_limitations() -> TestResult {
    let directory = demo("identical")?;
    let outcome = compare(&directory, "legacy.dat", &[])?;
    assert_eq!(outcome.code, EXIT_PASSED, "{}", outcome.err);
    assert!(
        outcome
            .out
            .contains("Result: passed with limitations (0 clusters, 0 differences)"),
        "{}",
        outcome.out
    );
    assert!(
        outcome.out.contains("Control totals: all equal"),
        "{}",
        outcome.out
    );
    let strict = compare(&directory, "legacy.dat", &["--fail-on-limitations"])?;
    assert_eq!(strict.code, EXIT_LIMITATIONS);
    Ok(())
}

/// Guards CMP-008: a tolerance rule removes the differences it covers.
/// A one-cent tolerance on the balance leaves four clusters.
#[test]
fn tolerance_rule() -> TestResult {
    let directory = demo("tolerance")?;
    let outcome = compare(&directory, "target.dat", &["--tolerance", "BALANCE=0.01"])?;
    assert!(outcome.out.contains("Clusters (4):"), "{}", outcome.out);
    assert!(!outcome.out.contains("BALANCE:"), "{}", outcome.out);
    Ok(())
}

/// Guards INT-001: invalid command lines and missing files fail without a verdict.
/// Usage problems exit with 3 and file problems with 4.
#[test]
fn invalid_invocations() -> TestResult {
    let directory = demo("invalid")?;
    assert_eq!(twinrun(&["frobnicate"])?.code, EXIT_INVALID_INPUT);
    let mut arguments = compare_args(&directory, "target.dat", &[])?;
    let position = arguments
        .iter()
        .position(|argument| argument == "--codepage")
        .ok_or("codepage present")?;
    arguments.drain(position..position.saturating_add(2));
    let borrowed: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let missing = twinrun(&borrowed)?;
    assert_eq!(missing.code, EXIT_INVALID_INPUT);
    assert!(
        missing.err.contains("missing required option --codepage"),
        "{}",
        missing.err
    );
    assert_eq!(
        compare(&directory, "target.dat", &["--colour", "red"])?.code,
        EXIT_INVALID_INPUT
    );
    assert_eq!(compare(&directory, "nope.dat", &[])?.code, EXIT_ENVIRONMENT);
    assert_eq!(
        compare(&directory, "target.dat", &["--key", "NOPE"])?.code,
        EXIT_INVALID_INPUT
    );
    Ok(())
}

/// Guards CMP-005: files out of key order stop the run with a hint, not a wrong result.
/// The hint names the EBCDIC key order option.
#[test]
fn unsorted_files_are_refused_with_a_hint() -> TestResult {
    let directory = demo("unsorted")?;
    let legacy = fs::read(directory.join("legacy.dat"))?;
    let (first, rest) = legacy.split_at_checked(33).ok_or("one record")?;
    fs::write(directory.join("shuffled.dat"), [rest, first].concat())?;
    let outcome = compare(&directory, "shuffled.dat", &[])?;
    assert_eq!(outcome.code, EXIT_INVALID_INPUT);
    assert!(
        outcome.err.contains("--key-order ebcdic"),
        "{}",
        outcome.err
    );
    Ok(())
}
