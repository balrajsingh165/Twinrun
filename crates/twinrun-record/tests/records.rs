//! End-to-end tests for `twinrun-record`: copybook source to typed cells.
//! Record bytes are built in each test from EBCDIC text and hand-packed numbers.

use std::error::Error;
use std::io::{self, Cursor, Read};

use twinrun_codec::{ByteOrder, CodePage, Decimal, DecodeError};
use twinrun_copybook::{Layout, SourceFormat, parse};
use twinrun_record::{
    ByteCoverage, Cell, CellError, DecodedRecord, FixedRecords, Options, Plan, PlanErrorKind,
    ReadError, RecordError, Scope,
};

/// Result type for tests, so helpers can fail with `?` instead of panicking.
/// Any error fails the test with its message.
type TestResult<T = ()> = Result<T, Box<dyn Error>>;

/// Options for EBCDIC code page 037 and big-endian binary, as written on z/OS.
/// The setting used by most tests.
fn zos() -> Options {
    Options::new(CodePage::Cp037, ByteOrder::BigEndian)
}

/// Encodes text in code page 037, padded with spaces to `width` characters.
/// Builds the text parts of test records.
fn text(value: &str, width: usize) -> TestResult<Vec<u8>> {
    Ok(CodePage::Cp037.encode(&format!("{value:<width$}"))?)
}

/// Parses free-format copybook source and compiles a plan for its first record.
/// Returns both so tests can map slots back to field names.
fn compile(source: &str, options: &Options) -> TestResult<(Layout, Plan)> {
    let layout = parse(source, SourceFormat::Free)?;
    let root = *layout.roots().first().ok_or("copybook has no record")?;
    let plan = Plan::new(&layout, Scope::Record(root), options)?;
    Ok((layout, plan))
}

/// Renders every cell as `NAME[indices]=value` for whole-record assertions.
/// Numbers print as decimal text and text cells keep their padding.
fn render(layout: &Layout, plan: &Plan, record: &DecodedRecord) -> Vec<String> {
    plan.slots()
        .iter()
        .zip(record.cells())
        .map(|(slot, &cell)| {
            let name = layout.qualified_name(slot.field).unwrap_or_default();
            let short = name.rsplit('.').next().unwrap_or_default().to_owned();
            let index = if slot.occurrence.is_empty() {
                String::new()
            } else {
                format!("{:?}", slot.occurrence)
            };
            let value = match cell {
                Cell::Number(number) => number.to_string(),
                Cell::Text { .. } => format!("'{}'", record.text(cell).unwrap_or_default()),
                Cell::Unparsed => "unparsed".to_owned(),
                Cell::Absent => "absent".to_owned(),
                Cell::Invalid(error) => format!("invalid {error:?}"),
            };
            format!("{short}{index}={value}")
        })
        .collect()
}

/// Decodes `bytes` with `plan` and renders the result.
/// Combines the two steps most tests need.
fn decode(layout: &Layout, plan: &Plan, bytes: &[u8]) -> TestResult<Vec<String>> {
    let mut record = DecodedRecord::new();
    plan.decode(bytes, &mut record)?;
    Ok(render(layout, plan, &record))
}

/// Guards CMP-003: a full account record decodes field by field from EBCDIC bytes.
/// Covers zoned, packed and binary numbers, text and filler in one record.
#[test]
fn account_record_decodes() -> TestResult {
    let (layout, plan) = compile(
        "01 ACCT-REC.
            05 REC-TYPE PIC X.          05 ACCT-NO PIC 9(10).
            05 ACCT-BAL PIC S9(11)V99 COMP-3.
            05 OPEN-DATE PIC 9(7).      05 CUST-NAME PIC X(30).
            05 BRANCH PIC S9(4) COMP.   05 FILLER PIC X(5).",
        &zos(),
    )?;
    let mut bytes = text("D0001234567", 11)?;
    bytes.extend([0x00, 0x00, 0x12, 0x34, 0x56, 0x78, 0x9D]);
    bytes.extend(text("2026347", 7)?);
    bytes.extend(text("JANE DOE", 30)?);
    bytes.extend([0xFF, 0xFE]);
    bytes.extend(text("", 5)?);
    assert_eq!(plan.record_length(), 62);
    let expected = [
        "REC-TYPE='D'",
        "ACCT-NO=1234567",
        "ACCT-BAL=-1234567.89",
        "OPEN-DATE=2026347",
        "CUST-NAME='JANE DOE                      '",
        "BRANCH=-2",
        "FILLER='     '",
    ];
    assert_eq!(decode(&layout, &plan, &bytes)?, expected);
    assert_eq!(
        plan.coverage(),
        ByteCoverage {
            semantic: 62,
            unparsed: 0,
            uncovered: 0
        }
    );
    Ok(())
}

/// Guards CMP-001: nested tables expand to one slot per occurrence, grouped by field.
/// Each field's occurrences are in row-major order and offsets step by occurrence size.
#[test]
fn nested_tables_expand() -> TestResult {
    let (layout, plan) = compile(
        "01 R. 05 ROW OCCURS 2. 10 CODE PIC X. 10 AMT OCCURS 2 PIC 9.",
        &zos(),
    )?;
    let offsets: Vec<(Vec<u32>, usize)> = plan
        .slots()
        .iter()
        .map(|slot| (slot.occurrence.clone(), slot.offset))
        .collect();
    let expected = vec![
        (vec![0], 0),
        (vec![1], 3),
        (vec![0, 0], 1),
        (vec![0, 1], 2),
        (vec![1, 0], 4),
        (vec![1, 1], 5),
    ];
    assert_eq!(offsets, expected);
    let rows = decode(&layout, &plan, &text("A12B34", 6)?)?;
    let expected = [
        "CODE[0]='A'",
        "CODE[1]='B'",
        "AMT[0, 0]=1",
        "AMT[0, 1]=2",
        "AMT[1, 0]=3",
        "AMT[1, 1]=4",
    ];
    assert_eq!(rows, expected);
    Ok(())
}

/// Guards CMP-001: `OCCURS DEPENDING ON` keeps only the occurrences the count allows.
/// Later occurrences are absent; a count outside the bounds or unreadable is reported.
#[test]
fn depending_on_controls_presence() -> TestResult {
    let (layout, plan) = compile(
        "01 R. 05 CNT PIC 9. 05 T OCCURS 1 TO 3 DEPENDING ON CNT PIC X.",
        &zos(),
    )?;
    assert!(
        plan.slots()
            .iter()
            .skip(1)
            .all(twinrun_record::Slot::is_conditional)
    );
    assert_eq!(
        decode(&layout, &plan, &text("2AB ", 4)?)?,
        ["CNT=2", "T[0]='A'", "T[1]='B'", "T[2]=absent"]
    );
    let out_of_range = |index: u32| format!("T[{index}]=invalid {:?}", CellError::CountOutOfRange);
    let too_many = decode(&layout, &plan, &text("4ABC", 4)?)?;
    let expected = [out_of_range(0), out_of_range(1), out_of_range(2)];
    assert_eq!(too_many.get(1..), Some(&expected[..]));
    let unreadable = decode(&layout, &plan, &text(" ABC", 4)?)?;
    let expected = format!("T[0]=invalid {:?}", CellError::CountUnavailable);
    assert_eq!(unreadable.get(1), Some(&expected));
    Ok(())
}

/// Guards CMP-001: each redefined area is decoded with exactly one definition.
/// The original definition is the default; a selected redefinition replaces it.
#[test]
fn redefinitions_are_selected_explicitly() -> TestResult {
    let source =
        "01 R. 05 RAW PIC X(4). 05 NUM REDEFINES RAW PIC 9(4). 05 SHORT REDEFINES RAW PIC X(2).";
    let (layout, plan) = compile(source, &zos())?;
    let bytes = text("0042", 4)?;
    assert_eq!(decode(&layout, &plan, &bytes)?, ["RAW='0042'"]);
    let mut options = zos();
    options.selected = vec![layout.find("NUM")?];
    let root = *layout.roots().first().ok_or("no record")?;
    let numeric = Plan::new(&layout, Scope::Record(root), &options)?;
    assert_eq!(decode(&layout, &numeric, &bytes)?, ["NUM=42"]);
    options.selected = vec![layout.find("SHORT")?];
    let short = Plan::new(&layout, Scope::Record(root), &options)?;
    assert_eq!(
        short.coverage(),
        ByteCoverage {
            semantic: 2,
            unparsed: 0,
            uncovered: 2
        }
    );
    Ok(())
}

/// Guards CMP-001: invalid selections are refused instead of decoding both definitions.
/// A field that redefines nothing cannot be selected, nor two redefinitions of one area.
#[test]
fn invalid_selections_are_refused() -> TestResult {
    let layout = parse(
        "01 R. 05 A PIC X(2). 05 B REDEFINES A PIC 99. 05 C REDEFINES A PIC XX.",
        SourceFormat::Free,
    )?;
    let root = *layout.roots().first().ok_or("no record")?;
    let attempt = |names: &[&str]| -> TestResult<PlanErrorKind> {
        let mut options = zos();
        for name in names {
            options.selected.push(layout.find(name)?);
        }
        match Plan::new(&layout, Scope::Record(root), &options) {
            Ok(_) => Err("selection must be refused".into()),
            Err(error) => Ok(error.kind),
        }
    };
    assert_eq!(attempt(&["A"])?, PlanErrorKind::InvalidSelection);
    assert_eq!(attempt(&["B", "C"])?, PlanErrorKind::ConflictingSelection);
    Ok(())
}

/// Guards CMP-016: a field that cannot be decoded is reported in its own cell.
/// The rest of the record still decodes, so one bad field hides nothing else.
#[test]
fn bad_fields_do_not_hide_good_ones() -> TestResult {
    let (layout, plan) = compile(
        "01 R. 05 A PIC 9(3). 05 B PIC S9(3) COMP-3. 05 C PIC X(2).",
        &zos(),
    )?;
    let mut bytes = text(" 12", 3)?;
    bytes.extend([0x12, 0x37]);
    bytes.extend(text("OK", 2)?);
    let invalid_digit = CellError::Decode(DecodeError::InvalidDigit {
        offset: 0,
        byte: 0x40,
    });
    let invalid_sign = CellError::Decode(DecodeError::InvalidSign { byte: 0x37 });
    let expected = [
        format!("A=invalid {invalid_digit:?}"),
        format!("B=invalid {invalid_sign:?}"),
        "C='OK'".to_owned(),
    ];
    assert_eq!(decode(&layout, &plan, &bytes)?, expected);
    Ok(())
}

/// Guards CMP-023: national text and floating point are unparsed and counted as such.
/// They are never decoded by guesswork.
#[test]
fn unparsed_fields_are_counted() -> TestResult {
    let (layout, plan) = compile("01 R. 05 N PIC N(2). 05 F COMP-2. 05 X PIC X(4).", &zos())?;
    let mut bytes = vec![0_u8; 12];
    bytes.extend(text("ABCD", 4)?);
    assert_eq!(
        decode(&layout, &plan, &bytes)?,
        ["N=unparsed", "F=unparsed", "X='ABCD'"]
    );
    assert_eq!(
        plan.coverage(),
        ByteCoverage {
            semantic: 4,
            unparsed: 12,
            uncovered: 0
        }
    );
    Ok(())
}

/// Guards CMP-003: byte order and sign position come from the options and the layout.
/// Little-endian binary and leading separate signs decode as declared.
#[test]
fn byte_order_and_sign_positions() -> TestResult {
    let source = "01 R. 05 B PIC S9(4) COMP-5. 05 L PIC S9(3) SIGN LEADING SEPARATE. 05 T PIC S9(2) SIGN TRAILING.";
    let (layout, plan) = compile(
        source,
        &Options::new(CodePage::Cp037, ByteOrder::LittleEndian),
    )?;
    let mut bytes = vec![0xFE, 0xFF];
    bytes.extend(text("-123", 4)?);
    bytes.extend([0xF4, 0xD2]);
    assert_eq!(decode(&layout, &plan, &bytes)?, ["B=-2", "L=-123", "T=-42"]);
    Ok(())
}

/// Guards CMP-005: a record of the wrong length is rejected as a whole.
/// Decoding never reads past the end or pads a short record.
#[test]
fn wrong_length_is_rejected() -> TestResult {
    let (_, plan) = compile("01 R. 05 A PIC X(4).", &zos())?;
    let mut record = DecodedRecord::new();
    let error = plan.decode(&[0x40; 3], &mut record);
    assert_eq!(
        error,
        Err(RecordError::LengthMismatch {
            expected: 4,
            actual: 3
        })
    );
    Ok(())
}

/// Guards CMP-001: scopes select a record or a fragment and refuse the wrong one.
/// A fragment below level 01 decodes all its top-level items together.
#[test]
fn scopes_are_validated() -> TestResult {
    let records = parse("01 A. 05 A1 PIC X. 01 B. 05 B1 PIC X.", SourceFormat::Free)?;
    let kind =
        |result: Result<Plan, twinrun_record::PlanError>| result.err().map(|error| error.kind);
    assert_eq!(
        kind(Plan::new(&records, Scope::Fragment, &zos())),
        Some(PlanErrorKind::AmbiguousRecord)
    );
    assert_eq!(
        kind(Plan::new(
            &records,
            Scope::Record(records.find("A1")?),
            &zos()
        )),
        Some(PlanErrorKind::NotARecord)
    );
    let fragment = parse("05 K PIC X(2). 05 V PIC 9(3).", SourceFormat::Free)?;
    let plan = Plan::new(&fragment, Scope::Fragment, &zos())?;
    assert_eq!(plan.record_length(), 5);
    assert_eq!(
        decode(&fragment, &plan, &text("AB123", 5)?)?,
        ["K='AB'", "V=123"]
    );
    let stranger = records.find("B1")?;
    assert_eq!(
        kind(Plan::new(&fragment, Scope::Record(stranger), &zos())),
        Some(PlanErrorKind::UnknownField)
    );
    Ok(())
}

/// Guards CMP-001: unsupported `DEPENDING ON` arrangements are refused when planning.
/// Each would make presence depend on data the plan cannot read in time.
#[test]
fn depending_on_arrangements_are_checked() -> TestResult {
    let cases = [
        (
            "01 R. 05 T OCCURS 1 TO 3 DEPENDING ON CNT PIC X. 05 CNT PIC 9.",
            PlanErrorKind::DependingOnAfterTable,
        ),
        (
            "01 R. 05 CNT PIC X. 05 T OCCURS 1 TO 3 DEPENDING ON CNT PIC X.",
            PlanErrorKind::DependingOnNotNumeric,
        ),
        (
            "01 R. 05 MISSING-NOT PIC 9. 05 T OCCURS 1 TO 3 DEPENDING ON CNT PIC X.",
            PlanErrorKind::DependingOnNotFound,
        ),
        (
            "01 R. 05 G OCCURS 2. 10 CNT PIC 9. 05 T OCCURS 1 TO 3 DEPENDING ON CNT PIC X.",
            PlanErrorKind::DependingOnInTable,
        ),
        (
            "01 R. 05 N PIC 9. 05 O OCCURS 1 TO 2 DEPENDING ON N. 10 I OCCURS 1 TO 2 DEPENDING ON N PIC X.",
            PlanErrorKind::NestedDependingOn,
        ),
    ];
    for (source, expected) in cases {
        let layout = parse(source, SourceFormat::Free)?;
        let root = *layout.roots().first().ok_or("no record")?;
        let kind = Plan::new(&layout, Scope::Record(root), &zos())
            .err()
            .map(|error| error.kind);
        assert_eq!(kind, Some(expected), "{source}");
    }
    Ok(())
}

/// Guards CAP-001: fixed-length records stream through one buffer.
/// A clean end returns `None`; a partial final record is reported with its length.
#[test]
fn fixed_records_stream() -> TestResult {
    let mut reader = FixedRecords::new(Cursor::new(b"AAAABBBBCC".to_vec()), 4)?;
    assert_eq!(reader.next_record()?, Some(&b"AAAA"[..]));
    assert_eq!(reader.next_record()?, Some(&b"BBBB"[..]));
    assert_eq!(
        reader.next_record(),
        Err(ReadError::TruncatedRecord { length: 2 })
    );
    assert_eq!(reader.records_read(), 2);
    let mut exact = FixedRecords::new(Cursor::new(b"AAAA".to_vec()), 4)?;
    assert_eq!(exact.next_record()?, Some(&b"AAAA"[..]));
    assert_eq!(exact.next_record()?, None);
    assert_eq!(
        FixedRecords::new(io::empty(), 0).err(),
        Some(ReadError::ZeroLength)
    );
    Ok(())
}

/// Byte source that returns one byte per read and interrupts before every byte.
/// Exercises partial reads and the interrupt retry path.
#[derive(Debug)]
struct Trickle {
    /// Remaining bytes.
    data: Vec<u8>,
    /// Whether the next read should report an interruption.
    interrupt_next: bool,
}

impl Read for Trickle {
    /// Alternates an interruption with a single byte.
    /// Returns zero once the data is exhausted.
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.interrupt_next = !self.interrupt_next;
        if !self.interrupt_next {
            return Err(io::Error::from(io::ErrorKind::Interrupted));
        }
        match (self.data.first().copied(), buffer.first_mut()) {
            (Some(byte), Some(slot)) => {
                *slot = byte;
                self.data.remove(0);
                Ok(1)
            }
            _ => Ok(0),
        }
    }
}

/// Guards CAP-001: records assemble correctly from partial and interrupted reads.
/// Real sources such as pipes and network files return short reads.
#[test]
fn partial_and_interrupted_reads_assemble() -> TestResult {
    let source = Trickle {
        data: b"ABCDEFGH".to_vec(),
        interrupt_next: true,
    };
    let mut reader = FixedRecords::new(source, 4)?;
    assert_eq!(reader.next_record()?, Some(&b"ABCD"[..]));
    assert_eq!(reader.next_record()?, Some(&b"EFGH"[..]));
    assert_eq!(reader.next_record()?, None);
    Ok(())
}

/// Guards CMP-021: decoding is deterministic and a reused buffer leaves no residue.
/// A second, shorter record replaces every cell of the first.
#[test]
fn reused_buffers_leave_no_residue() -> TestResult {
    let (layout, plan) = compile(
        "01 R. 05 CNT PIC 9. 05 T OCCURS 1 TO 2 DEPENDING ON CNT PIC X(3).",
        &zos(),
    )?;
    let mut record = DecodedRecord::new();
    plan.decode(&text("2ABCDEF", 7)?, &mut record)?;
    let first = render(&layout, &plan, &record);
    plan.decode(&text("1XYZ   ", 7)?, &mut record)?;
    assert_eq!(
        render(&layout, &plan, &record),
        ["CNT=1", "T[0]='XYZ'", "T[1]=absent"]
    );
    plan.decode(&text("2ABCDEF", 7)?, &mut record)?;
    assert_eq!(render(&layout, &plan, &record), first);
    assert_eq!(record.text_buffer(), "ABCDEF");
    let expected: Decimal = "2".parse()?;
    assert_eq!(record.cells().first(), Some(&Cell::Number(expected)));
    Ok(())
}

/// Guards CMP-023: a decoded record keeps its raw bytes for byte-wise comparison.
/// The reader decodes each record with its plan and stops cleanly at the end.
#[test]
fn decoding_reader_keeps_raw_bytes() -> TestResult {
    let (layout, plan) = compile("01 R. 05 N PIC N(1). 05 X PIC X.", &zos())?;
    let mut bytes = vec![0x00, 0x41];
    bytes.extend(text("A", 1)?);
    bytes.extend([0x00, 0x42]);
    bytes.extend(text("B", 1)?);
    let mut reader = twinrun_record::DecodingReader::new(Cursor::new(bytes), &plan)?;
    let mut record = DecodedRecord::new();
    assert!(reader.next_into(&mut record)?);
    assert_eq!(record.raw().get(..2), Some(&[0x00, 0x41][..]));
    assert_eq!(render(&layout, &plan, &record), ["N=unparsed", "X='A'"]);
    assert!(reader.next_into(&mut record)?);
    assert_eq!(record.raw().get(..2), Some(&[0x00, 0x42][..]));
    assert!(!reader.next_into(&mut record)?);
    assert_eq!(reader.records_read(), 2);
    Ok(())
}
