//! Acceptance tests for `twinrun-triage`: injected defects in, one cluster per defect out.
//! Records are generated from fixed rules, so every count below is exact and repeatable.

use std::error::Error;
use std::io::Cursor;

use twinrun_codec::{ByteOrder, CodePage};
use twinrun_compare::Comparison;
use twinrun_copybook::{SourceFormat, parse};
use twinrun_record::{DecodingReader, Options, Plan, Scope};
use twinrun_triage::{
    Cluster, Clusterer, Direction, ExampleValue, NumericPattern, Pattern, Signature, TextPattern,
};

/// Result type for tests, so helpers can fail with `?` instead of panicking.
/// Any error fails the test with its message.
type TestResult<T = ()> = Result<T, Box<dyn Error>>;

/// Record layout: slots 0 `ID`, 1 `NAME`, 2 `RATE`, 3 `AMT`, 4 `CODE`.
/// Rate and amount are packed decimals with two decimal places.
const LAYOUT: &str = "01 R. 05 ID PIC 9(6). 05 NAME PIC X(10). 05 RATE PIC S9(3)V99 COMP-3. 05 AMT PIC S9(7)V99 COMP-3. 05 CODE PIC X.";

/// Number of records in the generated corpus.
/// Large enough that every defect rule fires many times.
const RECORDS: u64 = 1000;

/// One generated record before encoding.
/// Defects are injected by changing these fields on the target side.
#[derive(Debug, Clone)]
struct Row {
    /// Business key.
    id: u64,
    /// Customer name, upper case.
    name: String,
    /// Rate in hundredths, below 10.00 so a hundredfold shift still fits.
    rate: i64,
    /// Amount in cents.
    amount: i64,
    /// One-letter code.
    code: char,
}

/// Packs a signed number of hundredths into a packed decimal of `digits` digits.
/// Written independently of the decoder under test.
fn packed(value: i64, digits: usize) -> Vec<u8> {
    let text = format!("{:0digits$}", value.unsigned_abs());
    let mut nibbles: Vec<u8> = text.bytes().map(|digit| digit.wrapping_sub(b'0')).collect();
    if nibbles.len().is_multiple_of(2) {
        nibbles.insert(0, 0);
    }
    nibbles.push(if value < 0 { 0xD } else { 0xC });
    nibbles
        .chunks(2)
        .map(|pair| {
            pair.iter().fold(0_u8, |byte, &nibble| {
                byte.wrapping_mul(16).wrapping_add(nibble)
            })
        })
        .collect()
}

/// Encodes a row as record bytes in code page 037.
/// The layout above defines the field order and sizes.
fn encode(row: &Row) -> TestResult<Vec<u8>> {
    let mut bytes = CodePage::Cp037.encode(&format!("{:06}{:<10}", row.id, row.name))?;
    bytes.extend(packed(row.rate, 5));
    bytes.extend(packed(row.amount, 9));
    bytes.extend(CodePage::Cp037.encode(&row.code.to_string())?);
    Ok(bytes)
}

/// Generates the legacy corpus: deterministic names, rates, amounts and codes.
/// Every value is derived from the key, so no random source is needed.
fn corpus() -> Vec<Row> {
    (1..=RECORDS)
        .map(|id| Row {
            id,
            name: format!("CUST{:05}", id.wrapping_mul(37) % 100_000),
            rate: i64::try_from(id % 900).unwrap_or(0).saturating_add(10),
            amount: i64::try_from(id.wrapping_mul(7919) % 10_000_000)
                .unwrap_or(0)
                .saturating_sub(5_000_000),
            code: if id.is_multiple_of(2) { 'A' } else { 'B' },
        })
        .collect()
}

/// Whether the target lost the record with this key: defect 4.
/// Records dropped this way carry no field differences.
fn dropped(id: u64) -> bool {
    id.is_multiple_of(17)
}

/// Builds the target corpus by injecting five defects into the legacy corpus.
/// Rounding, decimal point, case, dropped records and blanked codes, each on its own rule.
fn with_defects(legacy: &[Row]) -> Vec<Row> {
    legacy
        .iter()
        .filter(|row| !dropped(row.id))
        .map(|row| {
            let mut changed = row.clone();
            if row.id.is_multiple_of(7) {
                changed.amount = changed.amount.saturating_sub(1);
            }
            if row.id.is_multiple_of(11) {
                changed.rate = changed.rate.saturating_mul(100);
            }
            if row.id.is_multiple_of(13) {
                changed.name = changed.name.to_lowercase();
            }
            if row.id.is_multiple_of(19) {
                changed.code = ' ';
            }
            changed
        })
        .collect()
}

/// Counts the legacy keys that satisfy `rule` and were not dropped.
/// Gives the exact expected size of each field-level cluster.
fn expected(rule: u64) -> u64 {
    let hits = (1..=RECORDS)
        .filter(|id| id.is_multiple_of(rule) && !dropped(*id))
        .count();
    u64::try_from(hits).unwrap_or(0)
}

/// Runs the comparison of two corpora and clusters every difference.
/// Returns the clusters and the total number of differences.
fn cluster(
    legacy: &[Row],
    target: &[Row],
    examples: Option<usize>,
) -> TestResult<(Vec<Cluster>, u64)> {
    let layout = parse(LAYOUT, SourceFormat::Free)?;
    let root = *layout.roots().first().ok_or("no record")?;
    let plan = Plan::new(
        &layout,
        Scope::Record(root),
        &Options::new(CodePage::Cp037, ByteOrder::BigEndian),
    )?;
    let bytes = |rows: &[Row]| -> TestResult<Vec<u8>> {
        Ok(rows
            .iter()
            .map(encode)
            .collect::<TestResult<Vec<_>>>()?
            .concat())
    };
    let left = DecodingReader::new(Cursor::new(bytes(legacy)?), &plan)?;
    let right = DecodingReader::new(Cursor::new(bytes(target)?), &plan)?;
    let mut clusterer = Clusterer::new(&plan);
    if let Some(count) = examples {
        clusterer = clusterer.with_examples(count);
    }
    Comparison::new(&plan, vec![0])?.run(left, right, |difference| clusterer.add(difference))?;
    let total = clusterer.differences();
    Ok((clusterer.finish(), total))
}

/// Guards TRI-001: five injected defects map one to one onto five clusters.
/// The acceptance criterion of the requirement, with exact counts per cluster.
#[test]
fn five_defects_make_five_clusters() -> TestResult {
    let legacy = corpus();
    let (clusters, total) = cluster(&legacy, &with_defects(&legacy), None)?;
    let mut found: Vec<(Signature, u64)> = clusters
        .iter()
        .map(|cluster| (cluster.signature, cluster.count))
        .collect();
    found.sort();
    let mut wanted = vec![
        (
            Signature::Missing,
            u64::try_from((1..=RECORDS).filter(|id| dropped(*id)).count())?,
        ),
        (
            Signature::Field {
                slot: 1,
                pattern: Pattern::Text(TextPattern::Case),
            },
            expected(13),
        ),
        (
            Signature::Field {
                slot: 2,
                pattern: Pattern::Numeric(NumericPattern::Shifted {
                    direction: Direction::TargetHigher,
                    places: 2,
                }),
            },
            expected(11),
        ),
        (
            Signature::Field {
                slot: 3,
                pattern: Pattern::Numeric(NumericPattern::LastPlace(Direction::TargetLower)),
            },
            expected(7),
        ),
        (
            Signature::Field {
                slot: 4,
                pattern: Pattern::Text(TextPattern::TargetBlank),
            },
            expected(19),
        ),
    ];
    wanted.sort();
    assert_eq!(found, wanted);
    assert_eq!(
        clusters.iter().map(|cluster| cluster.count).sum::<u64>(),
        total
    );
    Ok(())
}

/// Guards TRI-002: each cluster shows its count, where it was first seen and examples.
/// Examples are capped, kept in order, and carry the key and both values.
#[test]
fn clusters_carry_counts_first_sight_and_examples() -> TestResult {
    let legacy = corpus();
    let (clusters, _) = cluster(&legacy, &with_defects(&legacy), None)?;
    let counts: Vec<u64> = clusters.iter().map(|cluster| cluster.count).collect();
    let mut sorted = counts.clone();
    sorted.sort_by(|left, right| right.cmp(left));
    assert_eq!(counts, sorted);
    let rounding = clusters
        .iter()
        .find(|cluster| matches!(cluster.signature, Signature::Field { slot: 3, .. }))
        .ok_or("rounding cluster")?;
    assert_eq!(rounding.examples.len(), twinrun_triage::DEFAULT_EXAMPLES);
    let first = rounding.examples.first().ok_or("one example")?;
    assert_eq!(first.key, vec![ExampleValue::Number("7".parse()?)]);
    assert_eq!(
        (first.legacy_record, first.target_record),
        (Some(7), Some(7))
    );
    let legacy_amount = legacy.get(6).ok_or("row 7")?.amount;
    let cents = |value: i64| -> TestResult<ExampleValue> {
        Ok(ExampleValue::Number(twinrun_codec::Decimal::new(
            value < 0,
            u128::from(value.unsigned_abs()),
            2,
        )?))
    };
    assert_eq!(first.legacy, Some(cents(legacy_amount)?));
    assert_eq!(first.target, Some(cents(legacy_amount.saturating_sub(1))?));
    Ok(())
}

/// Guards TRI-002: zero examples keeps counts only, so no record values are retained.
/// Useful when results must leave a restricted environment.
#[test]
fn examples_can_be_disabled() -> TestResult {
    let legacy = corpus();
    let (clusters, total) = cluster(&legacy, &with_defects(&legacy), Some(0))?;
    assert_eq!(clusters.len(), 5);
    assert!(clusters.iter().all(|cluster| cluster.examples.is_empty()));
    assert!(total > 0);
    Ok(())
}

/// Guards TRI-001: identical inputs produce no clusters.
/// The clustering adds nothing that the comparison did not report.
#[test]
fn identical_inputs_produce_no_clusters() -> TestResult {
    let legacy = corpus();
    let (clusters, total) = cluster(&legacy, &legacy, None)?;
    assert_eq!((clusters.len(), total), (0, 0));
    Ok(())
}

/// Guards CMP-021: clustering is deterministic.
/// The same differences always produce the same clusters in the same order.
#[test]
fn clustering_is_deterministic() -> TestResult {
    let legacy = corpus();
    let target = with_defects(&legacy);
    assert_eq!(
        cluster(&legacy, &target, None)?,
        cluster(&legacy, &target, None)?
    );
    Ok(())
}
