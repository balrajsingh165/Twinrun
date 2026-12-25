//! End-to-end tests for `twinrun-compare`: two record files in, differences out.
//! Records are built from EBCDIC text and hand-packed numbers; generated data uses a fixed seed.

use std::error::Error;
use std::io::Cursor;

use twinrun_codec::{ByteOrder, CodePage, Decimal};
use twinrun_compare::{
    CompareError, Comparison, ControlTotals, DifferenceKind, KeyOrder, Mismatch, Side, Summary,
    Value,
};
use twinrun_copybook::{Layout, SourceFormat, parse};
use twinrun_record::{DecodedRecord, DecodingReader, Options, Plan, Scope};

/// Result type for tests, so helpers can fail with `?` instead of panicking.
/// Any error fails the test with its message.
type TestResult<T = ()> = Result<T, Box<dyn Error>>;

/// Copybook used by most tests: a key, a name, a packed amount and a run timestamp.
/// Slots are 0 `ID`, 1 `NAME`, 2 `AMT` and 3 `TS`; records are 18 bytes.
const ACCOUNT: &str =
    "01 R. 05 ID PIC 9(4). 05 NAME PIC X(6). 05 AMT PIC S9(5)V99 COMP-3. 05 TS PIC X(4).";

/// Parses a copybook and compiles a plan for its first record in code page 037.
/// Returns the layout too, so differences can be shown by field name.
fn compile(source: &str) -> TestResult<(Layout, Plan)> {
    let layout = parse(source, SourceFormat::Free)?;
    let root = *layout.roots().first().ok_or("no record")?;
    let plan = Plan::new(
        &layout,
        Scope::Record(root),
        &Options::new(CodePage::Cp037, ByteOrder::BigEndian),
    )?;
    Ok((layout, plan))
}

/// Encodes text in code page 037, padded with spaces to `width` characters.
/// Builds the text parts of test records.
fn text(value: &str, width: usize) -> TestResult<Vec<u8>> {
    Ok(CodePage::Cp037.encode(&format!("{value:<width$}"))?)
}

/// Packs a signed number of cents into the four bytes of `PIC S9(5)V99 COMP-3`.
/// Written independently of the decoder under test.
fn packed_cents(cents: i64) -> Vec<u8> {
    let digits = format!("{:07}", cents.unsigned_abs() % 10_000_000);
    let mut nibbles: Vec<u8> = digits
        .bytes()
        .map(|digit| digit.wrapping_sub(b'0'))
        .collect();
    nibbles.push(if cents < 0 { 0xD } else { 0xC });
    nibbles
        .chunks(2)
        .map(|pair| {
            pair.iter().fold(0_u8, |byte, &nibble| {
                byte.wrapping_mul(16).wrapping_add(nibble)
            })
        })
        .collect()
}

/// Builds one account record.
/// `id` is written as four digits and `amount` in cents.
fn account(id: u32, name: &str, amount: i64, stamp: &str) -> TestResult<Vec<u8>> {
    let mut bytes = text(&format!("{id:04}"), 4)?;
    bytes.extend(text(name, 6)?);
    bytes.extend(packed_cents(amount));
    bytes.extend(text(stamp, 4)?);
    Ok(bytes)
}

/// Renders a value for difference listings.
/// Text keeps its padding trimmed on the right for readability.
fn show(value: Option<Value<'_>>) -> String {
    match value {
        Some(Value::Number(number)) => number.to_string(),
        Some(Value::Text(text)) => format!("'{}'", text.trim_end()),
        Some(Value::Bytes(bytes)) => format!("{bytes:02X?}"),
        Some(Value::Absent) => "absent".into(),
        Some(Value::Invalid(error)) => format!("invalid {error:?}"),
        None => "-".into(),
    }
}

/// Runs `comparison` over two lists of records and renders every difference.
/// Each line is `kind L<legacy> T<target> key=<key> <field>: <legacy> -> <target>`.
fn run(
    layout: &Layout,
    comparison: &Comparison<'_>,
    plan: &Plan,
    legacy: &[Vec<u8>],
    target: &[Vec<u8>],
) -> Result<(Summary, Vec<String>), CompareError> {
    let left = DecodingReader::new(Cursor::new(legacy.concat()), plan).map_err(|error| {
        CompareError::Stream {
            side: Side::Legacy,
            error: twinrun_record::StreamError::Read(error),
        }
    })?;
    let right = DecodingReader::new(Cursor::new(target.concat()), plan).map_err(|error| {
        CompareError::Stream {
            side: Side::Target,
            error: twinrun_record::StreamError::Read(error),
        }
    })?;
    let mut lines = Vec::new();
    let summary = comparison.run(left, right, |difference| {
        let key: Vec<String> = difference
            .key
            .values()
            .map(|value| show(Some(value)))
            .collect();
        let field = difference
            .slot
            .and_then(|slot| plan.slots().get(slot))
            .and_then(|slot| layout.qualified_name(slot.field))
            .map_or_else(
                || "-".into(),
                |name| name.rsplit('.').next().unwrap_or_default().to_owned(),
            );
        let fmt_record =
            |record: Option<u64>| record.map_or_else(|| "-".into(), |number| number.to_string());
        lines.push(format!(
            "{:?} L{} T{} key={} {field}: {} -> {}",
            difference.kind,
            fmt_record(difference.legacy_record),
            fmt_record(difference.target_record),
            key.join(","),
            show(difference.legacy),
            show(difference.target),
        ));
    })?;
    Ok((summary, lines))
}

/// Deterministic pseudo-random generator for test data.
/// A 64-bit linear congruential generator; the seed fixes every run.
struct Seeded(u64);

impl Seeded {
    /// Returns the next value below `bound`.
    /// Returns zero when `bound` is zero.
    fn below(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33).checked_rem(bound).unwrap_or(0)
    }
}

/// Generates `count` account records with ascending keys from a fixed seed.
/// Names and amounts vary; the timestamp is constant.
fn generated(count: u32, seed: u64) -> TestResult<Vec<Vec<u8>>> {
    let mut random = Seeded(seed);
    (1..=count)
        .map(|id| {
            let name = format!("N{:05}", random.below(100_000));
            let amount = i64::try_from(random.below(2_000_000))?.saturating_sub(1_000_000);
            account(id, &name, amount, "T001")
        })
        .collect()
}

/// Guards CMP-005: a dataset compared with itself yields no differences at all.
/// The first property PRD section 18 requires of the comparison engine.
#[test]
fn identical_inputs_have_no_differences() -> TestResult {
    let (layout, plan) = compile(ACCOUNT)?;
    let comparison = Comparison::new(&plan, vec![0])?;
    let records = generated(500, 7)?;
    let (summary, lines) = run(&layout, &comparison, &plan, &records, &records)?;
    assert_eq!(lines, Vec::<String>::new());
    assert_eq!(
        (
            summary.legacy_records,
            summary.target_records,
            summary.matched,
            summary.matched_different
        ),
        (500, 500, 500, 0)
    );
    Ok(())
}

/// Guards CMP-005: every injected mutation is found at the right record and field.
/// The second property PRD section 18 requires; each non-key field is mutated in turn.
#[test]
fn every_injected_mutation_is_found() -> TestResult {
    let (layout, plan) = compile(ACCOUNT)?;
    let comparison = Comparison::new(&plan, vec![0])?;
    let legacy = generated(60, 11)?;
    let mut random = Seeded(99);
    for (field, offset) in [("NAME", 4_usize), ("AMT", 10), ("TS", 14)] {
        for _ in 0..10 {
            let victim = usize::try_from(random.below(60))?;
            let mut target = legacy.clone();
            let record = target.get_mut(victim).ok_or("victim exists")?;
            let byte = record.get_mut(offset).ok_or("offset exists")?;
            *byte = if field == "AMT" {
                *byte ^ 0x10
            } else {
                0xC1 ^ (*byte & 0x01) ^ 0x01
            };
            let (summary, lines) = run(&layout, &comparison, &plan, &legacy, &target)?;
            assert_eq!(
                summary.field_differences, 1,
                "{field} at {victim}: {lines:?}"
            );
            let line = lines.first().ok_or("one difference")?;
            assert!(line.contains(&format!(" {field}: ")), "{line}");
            assert!(
                line.contains(&format!("L{} T{}", victim + 1, victim + 1)),
                "{line}"
            );
        }
    }
    Ok(())
}

/// Guards CMP-005: unmatched keys are reported as missing or extra, in key order.
/// Records with matching keys are paired and compared.
#[test]
fn missing_and_extra_records() -> TestResult {
    let (layout, plan) = compile(ACCOUNT)?;
    let comparison = Comparison::new(&plan, vec![0])?;
    let legacy = [
        account(1, "A", 100, "T")?,
        account(2, "B", 200, "T")?,
        account(3, "C", 300, "T")?,
        account(5, "E", 500, "T")?,
    ];
    let target = [
        account(1, "A", 100, "T")?,
        account(3, "C", 300, "T")?,
        account(4, "D", 400, "T")?,
        account(5, "E", 500, "T")?,
    ];
    let (summary, lines) = run(&layout, &comparison, &plan, &legacy, &target)?;
    assert_eq!(
        lines,
        [
            "Missing L2 T- key=2 -: - -> -",
            "Extra L- T3 key=4 -: - -> -"
        ]
    );
    assert_eq!((summary.matched, summary.missing, summary.extra), (3, 1, 1));
    Ok(())
}

/// Guards CMP-004: matched records report each differing field with both values.
/// Mirrors the rounding example of the PRD: 825.13 against 825.12.
#[test]
fn field_differences_carry_both_values() -> TestResult {
    let (layout, plan) = compile(ACCOUNT)?;
    let comparison = Comparison::new(&plan, vec![0])?;
    let legacy = [account(98, "SMITH", 82513, "T")?];
    let target = [account(98, "SMYTH", 82512, "T")?];
    let (summary, lines) = run(&layout, &comparison, &plan, &legacy, &target)?;
    assert_eq!(
        lines,
        [
            "Field(Value) L1 T1 key=98 NAME: 'SMITH' -> 'SMYTH'",
            "Field(Value) L1 T1 key=98 AMT: 825.13 -> 825.12",
        ]
    );
    assert_eq!(
        (summary.matched_different, summary.field_differences),
        (1, 2)
    );
    Ok(())
}

/// Guards CMP-008: a tolerance accepts differences within it and reports the rest.
/// A bound of 0.01 passes a one-cent gap and fails a two-cent gap.
#[test]
fn tolerance_applies_per_field() -> TestResult {
    let (layout, plan) = compile(ACCOUNT)?;
    let comparison = Comparison::new(&plan, vec![0])?.with_tolerance(2, "0.01".parse()?)?;
    let legacy = [account(1, "A", 1000, "T")?, account(2, "B", 1000, "T")?];
    let target = [account(1, "A", 1001, "T")?, account(2, "B", 1002, "T")?];
    let (_, lines) = run(&layout, &comparison, &plan, &legacy, &target)?;
    assert_eq!(lines, ["Field(Value) L2 T2 key=2 AMT: 10 -> 10.02"]);
    Ok(())
}

/// Guards CMP-022: an ignored field is not compared.
/// Mirrors journey A of the PRD, where a run timestamp is ignored by rule.
#[test]
fn ignored_fields_are_not_compared() -> TestResult {
    let (layout, plan) = compile(ACCOUNT)?;
    let comparison = Comparison::new(&plan, vec![0])?.ignoring(3)?;
    let (_, lines) = run(
        &layout,
        &comparison,
        &plan,
        &[account(1, "A", 1, "0101")?],
        &[account(1, "A", 1, "0202")?],
    )?;
    assert_eq!(lines, Vec::<String>::new());
    Ok(())
}

/// Guards CMP-005: repeated keys and undecodable keys are reported, never paired arbitrarily.
/// The run continues past them and counts each one.
#[test]
fn duplicate_and_invalid_keys_are_reported() -> TestResult {
    let (layout, plan) = compile(ACCOUNT)?;
    let comparison = Comparison::new(&plan, vec![0])?;
    let mut bad_key = account(2, "B", 2, "T")?;
    bad_key.splice(0..4, text("", 4)?);
    let legacy = [
        account(1, "A", 1, "T")?,
        account(1, "A2", 1, "T")?,
        bad_key,
        account(3, "C", 3, "T")?,
    ];
    let target = [account(1, "A", 1, "T")?, account(3, "C", 3, "T")?];
    let (summary, lines) = run(&layout, &comparison, &plan, &legacy, &target)?;
    assert_eq!(
        lines,
        [
            "DuplicateKey(Legacy) L2 T- key=1 -: - -> -",
            "InvalidKey(Legacy) L3 T- key= -: - -> -"
        ]
    );
    assert_eq!(
        (
            summary.matched,
            summary.legacy_duplicates,
            summary.legacy_invalid_keys
        ),
        (2, 1, 1)
    );
    Ok(())
}

/// Guards CMP-005: input out of key order stops the run instead of mispairing records.
/// The error names the side and the first out-of-order record.
#[test]
fn unsorted_input_stops_the_run() -> TestResult {
    let (layout, plan) = compile(ACCOUNT)?;
    let comparison = Comparison::new(&plan, vec![0])?;
    let legacy = [account(2, "B", 2, "T")?, account(1, "A", 1, "T")?];
    let result = run(
        &layout,
        &comparison,
        &plan,
        &legacy,
        &[account(1, "A", 1, "T")?],
    );
    assert_eq!(
        result.err(),
        Some(CompareError::Unsorted {
            side: Side::Legacy,
            record: 2
        })
    );
    Ok(())
}

/// Guards CMP-016: a value that decodes on one side only is a difference.
/// Identical decoding failures on both sides are counted, not reported.
#[test]
fn invalid_values_are_compared() -> TestResult {
    let (layout, plan) = compile(ACCOUNT)?;
    let comparison = Comparison::new(&plan, vec![0])?;
    let mut corrupt = account(1, "A", 100, "T")?;
    if let Some(sign) = corrupt.get_mut(13) {
        *sign = 0x07;
    }
    let (summary, lines) = run(
        &layout,
        &comparison,
        &plan,
        &[corrupt.clone()],
        &[account(1, "A", 100, "T")?],
    )?;
    assert_eq!(lines.len(), 1);
    assert!(
        lines
            .first()
            .is_some_and(|line| line.starts_with("Field(Invalid) L1 T1 key=1 AMT: invalid")),
        "{lines:?}"
    );
    assert_eq!(summary.invalid_on_both, 0);
    let (summary, lines) = run(&layout, &comparison, &plan, &[corrupt.clone()], &[corrupt])?;
    assert_eq!((lines.len(), summary.invalid_on_both), (0, 1));
    Ok(())
}

/// Guards CMP-023: unparsed fields are compared byte for byte.
/// National text is not decoded, but a changed byte is still found.
#[test]
fn unparsed_fields_are_compared_bytewise() -> TestResult {
    let (layout, plan) = compile("01 R. 05 ID PIC 9(2). 05 N PIC N(1).")?;
    let comparison = Comparison::new(&plan, vec![0])?;
    let mut legacy = text("01", 2)?;
    legacy.extend([0x00, 0x41]);
    let mut target = text("01", 2)?;
    target.extend([0x00, 0x42]);
    let (_, lines) = run(&layout, &comparison, &plan, &[legacy], &[target])?;
    assert_eq!(lines, ["Field(Value) L1 T1 key=1 N: [00, 41] -> [00, 42]"]);
    Ok(())
}

/// Guards CMP-005: a `DEPENDING ON` table with a different count differs in presence.
/// The count field and the extra occurrence are both reported.
#[test]
fn depending_on_presence_is_compared() -> TestResult {
    let (layout, plan) =
        compile("01 R. 05 ID PIC 9. 05 CNT PIC 9. 05 T OCCURS 1 TO 2 DEPENDING ON CNT PIC X.")?;
    let comparison = Comparison::new(&plan, vec![0])?;
    let (_, lines) = run(
        &layout,
        &comparison,
        &plan,
        &[text("12AB", 4)?],
        &[text("11A ", 4)?],
    )?;
    assert_eq!(
        lines,
        [
            "Field(Value) L1 T1 key=1 CNT: 2 -> 1",
            "Field(Presence) L1 T1 key=1 T: 'B' -> absent"
        ]
    );
    Ok(())
}

/// Guards CMP-005: keys may span several fields, compared left to right.
/// Records are paired only when every key field matches.
#[test]
fn composite_keys() -> TestResult {
    let (layout, plan) = compile("01 R. 05 BR PIC X(2). 05 NO PIC 9(2). 05 V PIC X.")?;
    let comparison = Comparison::new(&plan, vec![0, 1])?;
    let legacy = [text("AA01X", 5)?, text("AA02Y", 5)?, text("BB01Z", 5)?];
    let target = [text("AA01X", 5)?, text("BB01Z", 5)?, text("BB02W", 5)?];
    let (_, lines) = run(&layout, &comparison, &plan, &legacy, &target)?;
    assert_eq!(
        lines,
        [
            "Missing L2 T- key='AA',2 -: - -> -",
            "Extra L- T3 key='BB',2 -: - -> -"
        ]
    );
    Ok(())
}

/// Guards CMP-005: invalid configurations are refused before any record is read.
/// Covers an empty key, unusable key slots, misplaced tolerances and ignored keys.
#[test]
fn invalid_configurations_are_refused() -> TestResult {
    let (_, plan) =
        compile("01 R. 05 ID PIC 9(2). 05 NM PIC X. 05 N PIC N(1). 05 A PIC 9V9 COMP-3.")?;
    assert_eq!(
        Comparison::new(&plan, vec![]).err(),
        Some(CompareError::EmptyKey)
    );
    assert_eq!(
        Comparison::new(&plan, vec![9]).err(),
        Some(CompareError::InvalidKeySlot { slot: 9 })
    );
    assert_eq!(
        Comparison::new(&plan, vec![0, 0]).err(),
        Some(CompareError::InvalidKeySlot { slot: 0 })
    );
    assert_eq!(
        Comparison::new(&plan, vec![2]).err(),
        Some(CompareError::InvalidKeySlot { slot: 2 })
    );
    let base = Comparison::new(&plan, vec![0])?;
    assert_eq!(
        base.clone().with_tolerance(1, Decimal::ZERO).err(),
        Some(CompareError::InvalidSlot { slot: 1 })
    );
    assert_eq!(
        base.clone().with_tolerance(0, Decimal::ZERO).err(),
        Some(CompareError::InvalidSlot { slot: 0 })
    );
    assert_eq!(
        base.clone().with_tolerance(3, "-1".parse()?).err(),
        Some(CompareError::NegativeTolerance)
    );
    assert_eq!(
        base.clone().ignoring(0).err(),
        Some(CompareError::InvalidSlot { slot: 0 })
    );
    assert!(base.with_tolerance(3, "0.1".parse()?).is_ok());
    Ok(())
}

/// Adds every record of `records` to fresh control totals.
/// Decodes each record with `plan` first.
fn totals(plan: &Plan, records: &[Vec<u8>]) -> TestResult<ControlTotals> {
    let mut totals = ControlTotals::new(plan);
    let mut decoded = DecodedRecord::new();
    for record in records {
        plan.decode(record, &mut decoded)?;
        totals.add(&decoded)?;
    }
    Ok(totals)
}

/// Guards CMP-018: control totals ignore order and catch changed counts, sums and bytes.
/// Matching totals are a fast first pass; any mismatch proves a difference.
#[test]
fn control_totals() -> TestResult {
    let (_, plan) = compile(ACCOUNT)?;
    let records = generated(200, 3)?;
    let mut reversed = records.clone();
    reversed.reverse();
    let base = totals(&plan, &records)?;
    assert!(base.compare(&totals(&plan, &reversed)?).all_equal());
    assert_eq!(base.records(), 200);
    let mut changed = records.clone();
    if let Some(byte) = changed.get_mut(5).and_then(|record| record.get_mut(11)) {
        *byte ^= 0x10;
    }
    let comparison = base.compare(&totals(&plan, &changed)?);
    assert_eq!(
        (
            comparison.records_equal,
            comparison.differing_sums.clone(),
            comparison.hashes_equal
        ),
        (true, vec![2], false)
    );
    let shorter = records.get(1..).ok_or("records exist")?;
    assert!(!base.compare(&totals(&plan, shorter)?).records_equal);
    let renamed = {
        let mut copy = records.clone();
        if let Some(byte) = copy.get_mut(0).and_then(|record| record.get_mut(4)) {
            *byte = 0xC2;
        }
        copy
    };
    let comparison = base.compare(&totals(&plan, &renamed)?);
    assert!(comparison.differing_sums.is_empty() && !comparison.hashes_equal);
    Ok(())
}

/// Guards CMP-021: the same inputs always yield the same differences in the same order.
/// Runs the same comparison twice on generated data with differences.
#[test]
fn comparison_is_deterministic() -> TestResult {
    let (layout, plan) = compile(ACCOUNT)?;
    let comparison = Comparison::new(&plan, vec![0])?;
    let legacy = generated(100, 5)?;
    let target = generated(100, 6)?;
    let first = run(&layout, &comparison, &plan, &legacy, &target)?;
    let second = run(&layout, &comparison, &plan, &legacy, &target)?;
    assert_eq!(first, second);
    assert!(first.0.field_differences > 0);
    let kinds_present = first
        .1
        .iter()
        .all(|line| line.starts_with(&format!("{:?}", DifferenceKind::Field(Mismatch::Value))));
    assert!(kinds_present);
    Ok(())
}

/// Guards CMP-005: files sorted on z/OS align when the key order says so.
/// In EBCDIC letters sort before digits, so Unicode order rejects the same file as unsorted.
#[test]
fn ebcdic_collating_order_aligns_mainframe_sorted_files() -> TestResult {
    let (layout, plan) = compile("01 R. 05 K PIC X(2). 05 V PIC X.")?;
    let sorted_on_zos = [text("AAx", 3)?, text("ZZy", 3)?, text("11z", 3)?];
    let unicode = Comparison::new(&plan, vec![0])?;
    let result = run(&layout, &unicode, &plan, &sorted_on_zos, &sorted_on_zos);
    assert_eq!(
        result.err(),
        Some(CompareError::Unsorted {
            side: Side::Legacy,
            record: 3
        })
    );
    let ebcdic =
        Comparison::new(&plan, vec![0])?.with_key_order(KeyOrder::Collating(CodePage::Cp037));
    let mut target = sorted_on_zos.to_vec();
    if let Some(value) = target.get_mut(2).and_then(|record| record.get_mut(2)) {
        *value = 0xA8;
    }
    let (summary, lines) = run(&layout, &ebcdic, &plan, &sorted_on_zos, &target)?;
    assert_eq!(lines, ["Field(Value) L3 T3 key='11' V: 'z' -> 'y'"]);
    assert_eq!(summary.matched, 3);
    Ok(())
}
