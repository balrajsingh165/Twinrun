//! The `compare` command: align two record files by key, compare, cluster and report.
//! Produces a report value; rendering it as text or JSON is done elsewhere.

use std::fs::File;
use std::io::BufReader;

use twinrun_compare::{
    CompareError, Comparison, ControlTotals, KeyOrder, Summary, TotalsComparison,
};
use twinrun_record::{DecodedRecord, DecodingReader, Plan, ReadError, StreamError};
use twinrun_triage::{Cluster, Clusterer};

use crate::args::Parsed;
use crate::error::{CliError, environment, input};
use crate::setup::{Setup, load};

/// Options the `compare` command accepts.
/// Anything else is reported as a usage error.
pub(crate) const OPTIONS: [&str; 14] = [
    "copybook",
    "source-format",
    "record",
    "codepage",
    "byte-order",
    "legacy",
    "target",
    "key",
    "key-order",
    "tolerance",
    "ignore",
    "select",
    "output",
    "examples",
];

/// Overall outcome of a comparison.
/// A run with limitations is never reported as an unqualified pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    /// No differences and no limitations.
    Passed,
    /// No differences, but parts of the records were not verified.
    PassedWithLimitations,
    /// At least one difference was found.
    Failed,
}

/// Everything a comparison produced, ready to render.
/// Built once; text and JSON renderers read the same value.
#[derive(Debug)]
pub(crate) struct Report {
    /// The loaded copybook and plan, used to name fields.
    pub(crate) setup: Setup,
    /// Path of the legacy file.
    pub(crate) legacy_path: String,
    /// Path of the target file.
    pub(crate) target_path: String,
    /// Counts from the comparison.
    pub(crate) summary: Summary,
    /// Control totals of the two files compared.
    pub(crate) totals: TotalsComparison,
    /// Clusters, largest first.
    pub(crate) clusters: Vec<Cluster>,
    /// What this run did not verify.
    pub(crate) limitations: Vec<String>,
    /// Overall outcome.
    pub(crate) status: Status,
}

/// Runs the `compare` command and returns its report.
/// Fails without a verdict on bad options, unreadable files or unsorted input.
pub(crate) fn run(parsed: &Parsed) -> Result<Report, CliError> {
    parsed.check_known(&OPTIONS)?;
    let setup = load(parsed)?;
    let legacy_path = parsed.require("legacy")?.to_owned();
    let target_path = parsed.require("target")?.to_owned();
    let (comparison, ignored) = configure(&setup, parsed)?;
    let examples = match parsed.get("examples") {
        Some(text) => text.parse().map_err(|_| {
            CliError::Usage(format!("--examples must be a whole number, not {text}"))
        })?,
        None => 3,
    };
    let mut clusterer = Clusterer::new(&setup.plan).with_examples(examples);
    let legacy = open(&legacy_path, &setup.plan)?;
    let target = open(&target_path, &setup.plan)?;
    let summary = comparison
        .run(legacy, target, |difference| clusterer.add(difference))
        .map_err(map_compare)?;
    let totals = totals(&setup.plan, &legacy_path)?.compare(&totals(&setup.plan, &target_path)?);
    let clusters = clusterer.finish();
    let limitations = limitations(&setup, &summary, &ignored);
    let status = if !clusters.is_empty() {
        Status::Failed
    } else if limitations.is_empty() {
        Status::Passed
    } else {
        Status::PassedWithLimitations
    };
    Ok(Report {
        setup,
        legacy_path,
        target_path,
        summary,
        totals,
        clusters,
        limitations,
        status,
    })
}

/// Builds the comparison from `--key`, `--key-order`, `--tolerance` and `--ignore`.
/// Returns it with the names of the ignored fields, which the limitations must list.
fn configure<'plan>(
    setup: &'plan Setup,
    parsed: &Parsed,
) -> Result<(Comparison<'plan>, Vec<String>), CliError> {
    let mut key = Vec::new();
    for name in parsed.require("key")?.split(',') {
        match setup.slots_within(name.trim())?.as_slice() {
            [slot] => key.push(*slot),
            _ => {
                return Err(CliError::Usage(format!(
                    "key field {name} must be a single elementary field"
                )));
            }
        }
    }
    let mut comparison =
        Comparison::new(&setup.plan, key).map_err(|error| CliError::Usage(error.to_string()))?;
    comparison = match parsed.get("key-order").unwrap_or("unicode") {
        "unicode" => comparison,
        "ebcdic" => comparison.with_key_order(KeyOrder::Collating(crate::setup::code_page(
            parsed.require("codepage")?,
        )?)),
        other => {
            return Err(CliError::Usage(format!(
                "--key-order must be unicode or ebcdic, not {other}"
            )));
        }
    };
    for rule in parsed.all("tolerance") {
        let (name, bound) = rule.split_once('=').ok_or_else(|| {
            CliError::Usage(format!("--tolerance takes FIELD=AMOUNT, not {rule}"))
        })?;
        let bound = bound.parse().map_err(|_| {
            CliError::Usage(format!("tolerance for {name} is not a decimal number"))
        })?;
        for slot in setup.slots_within(name)? {
            comparison = comparison
                .with_tolerance(slot, bound)
                .map_err(|error| CliError::Usage(format!("{name}: {error}")))?;
        }
    }
    for name in parsed.all("ignore") {
        for slot in setup.slots_within(name)? {
            comparison = comparison
                .ignoring(slot)
                .map_err(|error| CliError::Usage(format!("{name}: {error}")))?;
        }
    }
    Ok((comparison, parsed.all("ignore").to_vec()))
}

/// Opens a record file for decoding with `plan`.
/// Failure to open is an environment error naming the file.
fn open<'plan>(
    path: &str,
    plan: &'plan Plan,
) -> Result<DecodingReader<'plan, BufReader<File>>, CliError> {
    let file =
        File::open(path).map_err(|error| environment(&format!("cannot open {path}"), error))?;
    DecodingReader::new(BufReader::new(file), plan).map_err(|error| input(path, error))
}

/// Computes the control totals of one file in a separate pass.
/// Fails on the same read and decode errors as the comparison.
fn totals(plan: &Plan, path: &str) -> Result<ControlTotals, CliError> {
    let mut reader = open(path, plan)?;
    let mut totals = ControlTotals::new(plan);
    let mut record = DecodedRecord::new();
    while reader
        .next_into(&mut record)
        .map_err(|error| stream_error(path, error))?
    {
        totals.add(&record).map_err(|error| input(path, error))?;
    }
    Ok(totals)
}

/// Maps a comparison failure to an error with the right exit code.
/// Unsorted input carries a hint about the key order option.
fn map_compare(error: CompareError) -> CliError {
    match error {
        CompareError::Stream { side, error } => stream_error(&format!("{side:?} file"), error),
        CompareError::Unsorted { .. } => CliError::Input(format!(
            "{error}; files must be sorted by the key, and files sorted on z/OS need --key-order ebcdic"
        )),
        other => CliError::Input(other.to_string()),
    }
}

/// Maps a read or decode failure: I/O problems are environmental, the rest are bad input.
/// The message names the file and the record length problem, never values.
fn stream_error(context: &str, error: StreamError) -> CliError {
    match error {
        StreamError::Read(ReadError::Io(_)) => environment(context, error),
        other => input(context, other),
    }
}

/// Lists what the run did not verify, for the limitations section.
/// Starting state is never controlled in a file comparison, so that limitation is always present.
fn limitations(setup: &Setup, summary: &Summary, ignored: &[String]) -> Vec<String> {
    let mut found = vec![
        "starting state not controlled: outputs were compared from supplied files (SED-007)"
            .to_owned(),
    ];
    if !ignored.is_empty() {
        found.push(format!(
            "ignored by rule and not compared: {}",
            ignored.join(", ")
        ));
    }
    let coverage = setup.plan.coverage();
    if coverage.unparsed > 0 {
        found.push(format!(
            "{} bytes per record compared only as raw bytes (unparsed)",
            coverage.unparsed
        ));
    }
    if coverage.uncovered > 0 {
        found.push(format!(
            "{} bytes per record not decoded by any field",
            coverage.uncovered
        ));
    }
    if summary.invalid_on_both > 0 {
        found.push(format!(
            "{} values failed to decode identically on both sides",
            summary.invalid_on_both
        ));
    }
    found
}
