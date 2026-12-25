//! Renders a comparison report as readable text or as JSON for pipelines.
//! Both renderings are deterministic: the same report always yields the same bytes.

use std::fmt::Write as _;
use std::io::{self, Write};

use twinrun_compare::Side;
use twinrun_triage::{
    Cluster, Direction, Example, ExampleValue, NumericPattern, Pattern, Signature, TextPattern,
};

use crate::compare::{Report, Status};

/// Returns the status as written in reports.
/// A run with limitations is never shown as an unqualified pass.
const fn status_text(status: Status) -> &'static str {
    match status {
        Status::Passed => "passed",
        Status::PassedWithLimitations => "passed with limitations",
        Status::Failed => "failed",
    }
}

/// Returns the word for which side a direction favours.
/// Used inside pattern descriptions.
const fn higher_or_lower(direction: Direction) -> &'static str {
    match direction {
        Direction::TargetHigher => "higher",
        Direction::TargetLower => "lower",
    }
}

/// Returns a stable identifier and a sentence describing a field-level pattern.
/// The identifier is meant for machines, the sentence for people.
fn pattern_text(pattern: Pattern) -> (&'static str, String) {
    match pattern {
        Pattern::Numeric(NumericPattern::LastPlace(direction)) => (
            "last-place",
            format!(
                "one unit in the last decimal place, target {}; check rounding",
                higher_or_lower(direction)
            ),
        ),
        Pattern::Numeric(NumericPattern::SignFlipped) => {
            ("sign-flipped", "sign is reversed".to_owned())
        }
        Pattern::Numeric(NumericPattern::Shifted { direction, places }) => (
            "shifted",
            format!(
                "target magnitude {places} decimal places {}; check the implied decimal point",
                higher_or_lower(direction)
            ),
        ),
        Pattern::Numeric(NumericPattern::Other(direction)) => (
            "numeric",
            format!("target is {}", higher_or_lower(direction)),
        ),
        Pattern::Text(TextPattern::TrailingSpaces) => (
            "trailing-spaces",
            "differs only in trailing spaces".to_owned(),
        ),
        Pattern::Text(TextPattern::Padding) => (
            "padding",
            "differs only in leading or trailing spaces".to_owned(),
        ),
        Pattern::Text(TextPattern::Case) => ("case", "differs only in letter case".to_owned()),
        Pattern::Text(TextPattern::LegacyBlank) => {
            ("legacy-blank", "blank on the legacy side".to_owned())
        }
        Pattern::Text(TextPattern::TargetBlank) => {
            ("target-blank", "blank on the target side".to_owned())
        }
        Pattern::Text(TextPattern::Other) => ("text", "text differs".to_owned()),
        Pattern::Bytes => ("bytes", "unparsed bytes differ".to_owned()),
        Pattern::Presence(Direction::TargetHigher) => (
            "presence",
            "occurrence present only in the target".to_owned(),
        ),
        Pattern::Presence(Direction::TargetLower) => (
            "presence",
            "occurrence present only in the legacy file".to_owned(),
        ),
        Pattern::LegacyInvalid(error) => (
            "legacy-invalid",
            format!("legacy value cannot be decoded ({error:?})"),
        ),
        Pattern::TargetInvalid(error) => (
            "target-invalid",
            format!("target value cannot be decoded ({error:?})"),
        ),
        Pattern::Kind => ("kind", "values are of different kinds".to_owned()),
    }
}

/// Returns the field name, identifier and description of a cluster.
/// Record-level clusters have no field.
fn describe(report: &Report, signature: Signature) -> (Option<String>, &'static str, String) {
    let side = |side: Side| match side {
        Side::Legacy => "legacy file",
        Side::Target => "target file",
    };
    match signature {
        Signature::Missing => (
            None,
            "missing",
            "records missing from the target".to_owned(),
        ),
        Signature::Extra => (None, "extra", "records only in the target".to_owned()),
        Signature::DuplicateKey(which) => (
            None,
            "duplicate-key",
            format!("repeated keys in the {}", side(which)),
        ),
        Signature::InvalidKey(which) => (
            None,
            "invalid-key",
            format!("undecodable keys in the {}", side(which)),
        ),
        Signature::Field { slot, pattern } => {
            let (id, text) = pattern_text(pattern);
            (Some(report.setup.slot_name(slot)), id, text)
        }
    }
}

/// Renders an example value for people.
/// Text is quoted with trailing spaces removed; bytes are shown in hexadecimal.
fn value_text(value: &ExampleValue) -> String {
    match value {
        ExampleValue::Number(number) => number.to_string(),
        ExampleValue::Text(text) => format!("\"{}\"", text.trim_end()),
        ExampleValue::Bytes(bytes) => hex(bytes),
        ExampleValue::Absent => "(absent)".to_owned(),
        ExampleValue::Invalid(error) => format!("(invalid: {error:?})"),
    }
}

/// Encodes bytes as upper-case hexadecimal without separators.
/// Used for unparsed values in both renderings.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(
        String::with_capacity(bytes.len().saturating_mul(2)),
        |mut text, byte| {
            let _ = write!(text, "{byte:02X}");
            text
        },
    )
}

/// Renders one example on one line for people.
/// Record-level examples show the key and record positions only.
fn example_text(example: &Example) -> String {
    let key: Vec<String> = example.key.iter().map(value_text).collect();
    let position = match (example.legacy_record, example.target_record) {
        (Some(legacy), Some(target)) => format!("legacy record {legacy}, target record {target}"),
        (Some(legacy), None) => format!("legacy record {legacy}"),
        (None, Some(target)) => format!("target record {target}"),
        (None, None) => String::new(),
    };
    match (&example.legacy, &example.target) {
        (Some(legacy), Some(target)) => format!(
            "key {}: {} -> {}  ({position})",
            key.join(","),
            value_text(legacy),
            value_text(target)
        ),
        _ => format!("key {}  ({position})", key.join(",")),
    }
}

/// Writes the report as text for people.
/// Sections: inputs, counts, control totals, clusters, limitations, result.
pub(crate) fn write_text(report: &Report, out: &mut dyn Write) -> io::Result<()> {
    let summary = &report.summary;
    writeln!(out, "Twinrun {} compare", env!("CARGO_PKG_VERSION"))?;
    writeln!(
        out,
        "  legacy  {}  ({} records)",
        report.legacy_path, summary.legacy_records
    )?;
    writeln!(
        out,
        "  target  {}  ({} records)",
        report.target_path, summary.target_records
    )?;
    writeln!(out)?;
    writeln!(
        out,
        "Matched {}, of which {} differ. Missing {}, extra {}. Duplicate keys {} legacy, {} target. Undecodable keys {} legacy, {} target.",
        summary.matched,
        summary.matched_different,
        summary.missing,
        summary.extra,
        summary.legacy_duplicates,
        summary.target_duplicates,
        summary.legacy_invalid_keys,
        summary.target_invalid_keys
    )?;
    let totals = if report.totals.all_equal() {
        "all equal (a fast check, not proof of equality)"
    } else {
        "differ"
    };
    writeln!(out, "Control totals: {totals}")?;
    writeln!(out)?;
    write_clusters_text(report, out)?;
    writeln!(out, "Limitations:")?;
    for limitation in &report.limitations {
        writeln!(out, "  - {limitation}")?;
    }
    writeln!(out)?;
    writeln!(
        out,
        "Result: {} ({} clusters, {} differences)",
        status_text(report.status),
        report.clusters.len(),
        difference_count(report)
    )
}

/// Writes the clusters section of the text report.
/// Each cluster shows its count, its description and its examples.
fn write_clusters_text(report: &Report, out: &mut dyn Write) -> io::Result<()> {
    if report.clusters.is_empty() {
        writeln!(out, "No differences.")?;
        return writeln!(out);
    }
    writeln!(out, "Clusters ({}):", report.clusters.len())?;
    for (number, cluster) in report.clusters.iter().enumerate() {
        let (field, _, text) = describe(report, cluster.signature);
        let label = field.map_or(text.clone(), |name| format!("{name}: {text}"));
        writeln!(
            out,
            "  {:>2}. {label}  [{}]",
            number.saturating_add(1),
            cluster.count
        )?;
        for example in &cluster.examples {
            writeln!(out, "        e.g. {}", example_text(example))?;
        }
    }
    writeln!(out)
}

/// Returns the total number of differences across all clusters.
/// Equals the number of differences the comparison reported.
fn difference_count(report: &Report) -> u64 {
    report.clusters.iter().map(|cluster| cluster.count).sum()
}

/// Escapes text for a JSON string literal.
/// Quotes, backslashes and control characters are escaped; everything else is kept.
fn json_string(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len().saturating_add(2));
    escaped.push('"');
    for character in text.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            control if u32::from(control) < 0x20 => {
                let _ = write!(escaped, "\\u{:04x}", u32::from(control));
            }
            other => escaped.push(other),
        }
    }
    escaped.push('"');
    escaped
}

/// Renders an example value as a JSON object naming its kind.
/// Numbers are strings, so no precision is lost to binary floating point.
fn value_json(value: &ExampleValue) -> String {
    match value {
        ExampleValue::Number(number) => {
            format!("{{\"number\":{}}}", json_string(&number.to_string()))
        }
        ExampleValue::Text(text) => format!("{{\"text\":{}}}", json_string(text)),
        ExampleValue::Bytes(bytes) => format!("{{\"bytes\":{}}}", json_string(&hex(bytes))),
        ExampleValue::Absent => "{\"absent\":true}".to_owned(),
        ExampleValue::Invalid(error) => {
            format!("{{\"invalid\":{}}}", json_string(&format!("{error:?}")))
        }
    }
}

/// Renders an optional number as JSON, using `null` for none.
/// Used for record positions.
fn optional_json(value: Option<u64>) -> String {
    value.map_or_else(|| "null".to_owned(), |number| number.to_string())
}

/// Renders one example as a JSON object.
/// Missing values are `null`.
fn example_json(example: &Example) -> String {
    let key: Vec<String> = example.key.iter().map(value_json).collect();
    let value =
        |value: &Option<ExampleValue>| value.as_ref().map_or_else(|| "null".to_owned(), value_json);
    format!(
        "{{\"legacy_record\":{},\"target_record\":{},\"key\":[{}],\"legacy\":{},\"target\":{}}}",
        optional_json(example.legacy_record),
        optional_json(example.target_record),
        key.join(","),
        value(&example.legacy),
        value(&example.target)
    )
}

/// Renders one cluster as a JSON object.
/// Carries the field, a stable pattern identifier, a description, counts and examples.
fn cluster_json(report: &Report, cluster: &Cluster) -> String {
    let (field, pattern, description) = describe(report, cluster.signature);
    let field = field.map_or_else(|| "null".to_owned(), |name| json_string(&name));
    let examples: Vec<String> = cluster.examples.iter().map(example_json).collect();
    format!(
        "{{\"field\":{field},\"pattern\":{},\"description\":{},\"count\":{},\"first\":{},\"examples\":[{}]}}",
        json_string(pattern),
        json_string(&description),
        cluster.count,
        cluster.first,
        examples.join(",")
    )
}

/// Writes the report as one JSON document for pipelines and coding agents.
/// Keys appear in a fixed order and decimals are strings.
pub(crate) fn write_json(report: &Report, out: &mut dyn Write) -> io::Result<()> {
    let summary = &report.summary;
    let clusters: Vec<String> = report
        .clusters
        .iter()
        .map(|cluster| cluster_json(report, cluster))
        .collect();
    let limitations: Vec<String> = report
        .limitations
        .iter()
        .map(|text| json_string(text))
        .collect();
    writeln!(
        out,
        "{{\"tool\":\"twinrun\",\"version\":{},\"status\":{},\"legacy\":{{\"path\":{},\"records\":{}}},\"target\":{{\"path\":{},\"records\":{}}},\"summary\":{{\"matched\":{},\"matched_different\":{},\"missing\":{},\"extra\":{},\"legacy_duplicates\":{},\"target_duplicates\":{},\"legacy_invalid_keys\":{},\"target_invalid_keys\":{},\"field_differences\":{},\"invalid_on_both\":{}}},\"control_totals_equal\":{},\"limitations\":[{}],\"clusters\":[{}]}}",
        json_string(env!("CARGO_PKG_VERSION")),
        json_string(status_text(report.status)),
        json_string(&report.legacy_path),
        summary.legacy_records,
        json_string(&report.target_path),
        summary.target_records,
        summary.matched,
        summary.matched_different,
        summary.missing,
        summary.extra,
        summary.legacy_duplicates,
        summary.target_duplicates,
        summary.legacy_invalid_keys,
        summary.target_invalid_keys,
        summary.field_differences,
        summary.invalid_on_both,
        report.totals.all_equal(),
        limitations.join(","),
        clusters.join(",")
    )
}
