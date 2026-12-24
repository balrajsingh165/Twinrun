//! Layout tests for `twinrun-copybook` through its public interface.
//! Each test docstring names the requirement it guards.

use std::error::Error;
use std::fmt::Write as _;

use twinrun_copybook::{
    Elementary, Field, FieldKind, Layout, LookupError, MAX_ENTRIES, NumericStorage, Occurs,
    ParseError, ParseErrorKind, SignPosition, SourceFormat, parse,
};

/// Result type for tests, so helpers can fail with `?` instead of panicking.
/// Any error fails the test with its message.
type TestResult<T = ()> = Result<T, Box<dyn Error>>;

/// Offset, size of one occurrence and extent of a field, in bytes.
/// The unit of every geometry assertion below.
type Geometry = (usize, usize, usize);

/// Parses free-format source.
/// Errors are returned for the test to propagate.
fn layout(source: &str) -> Result<Layout, ParseError> {
    parse(source, SourceFormat::Free)
}

/// Returns the field at a qualified path.
/// Fails when the path does not name exactly one field.
fn field<'layout>(layout: &'layout Layout, path: &str) -> TestResult<&'layout Field> {
    let id = layout.find(path)?;
    Ok(layout
        .field(id)
        .ok_or("identifier does not belong to the layout")?)
}

/// Asserts the geometry of every listed field.
/// Reports the path of the first field that differs.
fn assert_geometry(layout: &Layout, expected: &[(&str, Geometry)]) -> TestResult {
    for &(path, geometry) in expected {
        let found = field(layout, path)?;
        assert_eq!((found.offset, found.size, found.extent), geometry, "{path}");
    }
    Ok(())
}

/// Returns the error for source that must be rejected.
/// Fails when the source parses.
fn failure(source: &str) -> TestResult<ParseError> {
    match layout(source) {
        Ok(_) => Err("copybook must be rejected".into()),
        Err(error) => Ok(error),
    }
}

/// Asserts that each source fails with the given line and category.
/// Reports the source of the first case that differs.
fn assert_failures(cases: &[(&str, u32, ParseErrorKind)]) -> TestResult {
    for &(source, line, kind) in cases {
        assert_eq!(failure(source)?, ParseError::new(line, kind), "{source:?}");
    }
    Ok(())
}

/// Builds a numeric elementary kind.
/// Shortens the expected values in type assertions.
fn numeric(digits: u32, scale: u32, signed: bool, storage: NumericStorage) -> FieldKind {
    FieldKind::Elementary(Elementary::Numeric {
        digits,
        scale,
        signed,
        storage,
    })
}

/// Guards CMP-001: a typical account record resolves to exact offsets and sizes.
/// Covers display, packed and binary numerics, text and an unnamed filler.
#[test]
fn account_record_resolves_exactly() -> TestResult {
    let record = layout(
        "01 ACCT-REC.
            05 REC-TYPE      PIC X.
            05 ACCT-NO       PIC 9(10).
            05 ACCT-BAL      PIC S9(11)V99 COMP-3.
            05 OPEN-DATE     PIC 9(7).
            05 CUST-NAME     PIC X(30).
            05 BRANCH-CODE   PIC S9(4) COMP.
            05 FILLER        PIC X(5).",
    )?;
    assert_geometry(
        &record,
        &[
            ("REC-TYPE", (0, 1, 1)),
            ("ACCT-NO", (1, 10, 10)),
            ("ACCT-BAL", (11, 7, 7)),
            ("OPEN-DATE", (18, 7, 7)),
            ("CUST-NAME", (25, 30, 30)),
            ("BRANCH-CODE", (55, 2, 2)),
            ("ACCT-REC", (0, 62, 62)),
        ],
    )?;
    let filler = record.fields().last().ok_or("no fields")?;
    assert_eq!(
        (filler.name.as_deref(), filler.offset, filler.size),
        (None, 57, 5)
    );
    let name = record.qualified_name(record.find("CUST-NAME")?);
    assert_eq!(name.as_deref(), Some("ACCT-REC.CUST-NAME"));
    Ok(())
}

/// Guards CMP-001: elementary types carry digits, scale, sign and storage.
/// A packed balance and a binary branch code resolve to their decoders' inputs.
#[test]
fn account_record_types() -> TestResult {
    let record =
        layout("01 R. 05 BAL PIC S9(11)V99 COMP-3. 05 BR PIC S9(4) COMP. 05 NM PIC X(3).")?;
    assert_eq!(
        field(&record, "R.BAL")?.kind,
        numeric(13, 2, true, NumericStorage::Packed)
    );
    assert_eq!(
        field(&record, "BR")?.kind,
        numeric(4, 0, true, NumericStorage::Binary)
    );
    let text = FieldKind::Elementary(Elementary::Alphanumeric { length: 3 });
    assert_eq!(field(&record, "NM")?.kind, text);
    assert_eq!(field(&record, "R")?.kind, FieldKind::Group);
    Ok(())
}

/// Guards CMP-001: `REDEFINES` reuses storage and nested `OCCURS` multiplies it.
/// Offsets inside a table are those of the first occurrence.
#[test]
fn redefines_and_nested_occurs() -> TestResult {
    let record = layout(
        "01 R.
            05 A PIC X(10).
            05 B REDEFINES A.
               10 B1 PIC 9(4).
               10 B2 PIC X(6).
            05 C REDEFINES A PIC 9(10).
            05 T OCCURS 3 TIMES.
               10 T1 PIC X(2).
               10 T2 PIC S9(3) COMP-3.
               10 T3 OCCURS 2 TIMES PIC X.
            05 Z PIC X.",
    )?;
    assert_geometry(
        &record,
        &[
            ("A", (0, 10, 10)),
            ("B", (0, 10, 10)),
            ("B2", (4, 6, 6)),
            ("C", (0, 10, 10)),
            ("T", (10, 6, 18)),
            ("T2", (12, 2, 2)),
            ("T3", (14, 1, 2)),
            ("Z", (28, 1, 1)),
            ("R", (0, 29, 29)),
        ],
    )?;
    assert_eq!(field(&record, "C")?.redefines, Some(record.find("A")?));
    let occurs = Occurs {
        min: 3,
        max: 3,
        depending_on: None,
    };
    assert_eq!(field(&record, "T")?.occurs, Some(occurs));
    Ok(())
}

/// Guards CMP-001: storage sizes follow picture and usage for every supported form.
/// Binary widths step at 4, 9 and 18 digits; packed holds two digits per byte.
#[test]
fn storage_sizes_by_usage() -> TestResult {
    let record = layout(
        "01 S.
            05 B4  PIC 9(4) COMP.      05 B5  PIC 9(5) BINARY.
            05 B9  PIC S9(9) COMP-5.   05 B10 PIC 9(10) COMP-4.
            05 B18 PIC 9(18) COMP.     05 P1  PIC 9 COMP-3.
            05 P6  PIC 9(6) COMP-3.    05 P7  PIC S9(7) PACKED-DECIMAL.
            05 Z   PIC S9(5) SIGN LEADING SEPARATE.
            05 NAT PIC N(5).           05 F1  COMP-1.
            05 F2  COMP-2.             05 ED  PIC ZZ,ZZ9.99CR.",
    )?;
    let sizes = [
        ("B4", 2),
        ("B5", 4),
        ("B9", 4),
        ("B10", 8),
        ("B18", 8),
        ("P1", 1),
        ("P6", 4),
        ("P7", 4),
        ("Z", 6),
        ("NAT", 10),
        ("F1", 4),
        ("F2", 8),
        ("ED", 11),
    ];
    for (name, size) in sizes {
        assert_eq!(field(&record, name)?.size, size, "{name}");
    }
    let zoned = NumericStorage::Zoned(SignPosition::LeadingSeparate);
    assert_eq!(field(&record, "Z")?.kind, numeric(5, 0, true, zoned));
    assert_eq!(
        field(&record, "B9")?.kind,
        numeric(9, 0, true, NumericStorage::NativeBinary)
    );
    Ok(())
}

/// Guards CMP-001: a group's usage applies to its elementary items.
/// An item's own usage overrides the inherited one.
#[test]
fn group_usage_is_inherited() -> TestResult {
    let record =
        layout("01 R. 05 G COMP-3. 10 X PIC S9(5). 10 Y PIC 9(4) DISPLAY. 05 W PIC 9(4).")?;
    assert_eq!(
        field(&record, "X")?.kind,
        numeric(5, 0, true, NumericStorage::Packed)
    );
    assert_geometry(
        &record,
        &[("X", (0, 3, 3)), ("Y", (3, 4, 4)), ("W", (7, 4, 4))],
    )
}

/// Guards CMP-001: `OCCURS DEPENDING ON` reserves storage for the maximum count.
/// The controlling field name is kept for per-record resolution.
#[test]
fn occurs_depending_on_uses_the_maximum() -> TestResult {
    let record =
        layout("01 R. 05 CNT PIC 9(2). 05 T OCCURS 1 TO 10 TIMES DEPENDING ON CNT PIC X(3).")?;
    assert_geometry(&record, &[("T", (2, 3, 30)), ("R", (0, 32, 32))])?;
    let expected = Occurs {
        min: 1,
        max: 10,
        depending_on: Some("CNT".into()),
    };
    assert_eq!(field(&record, "T")?.occurs, Some(expected));
    Ok(())
}

/// Guards CMP-001: several records may share a copybook, and a record may redefine another.
/// A record-level redefinition may be larger than its target.
#[test]
fn multiple_records_and_record_redefinition() -> TestResult {
    let records =
        layout("01 A. 05 A1 PIC X(4). 01 B REDEFINES A. 05 B1 PIC X(8). 77 CTR PIC 9(4) COMP.")?;
    assert_eq!(records.roots().len(), 3);
    assert_geometry(
        &records,
        &[
            ("A", (0, 4, 4)),
            ("B", (0, 8, 8)),
            ("B1", (0, 8, 8)),
            ("CTR", (0, 2, 2)),
        ],
    )
}

/// Guards CMP-001: top-level items of a copybook that starts below level 01 sit end to end.
/// This is the common form of copybooks included under a record in the program.
#[test]
fn copybook_without_a_record_level() -> TestResult {
    let source = concat!(
        "000100* INCLUDED UNDER 01 IN THE PROGRAM\n",
        "000200     05  KEY-PART.\n",
        "000300         10  K1  PIC X(3).\n",
        "000400         10  K2  PIC 9(5) COMP-3.\n",
        "000500     05  DATA-PART PIC X(20).\n",
    );
    let fragment = parse(source, SourceFormat::Fixed)?;
    assert_eq!(fragment.roots().len(), 2);
    assert_geometry(&fragment, &[("K2", (3, 3, 3)), ("DATA-PART", (6, 20, 20))])?;
    assert_eq!(field(&fragment, "K1")?.line, 3);
    let redefined = layout("05 A PIC X(4). 05 B REDEFINES A PIC 9(4). 05 C PIC X.")?;
    assert_geometry(&redefined, &[("B", (0, 4, 4)), ("C", (4, 1, 1))])
}

/// Guards CMP-001: lookups qualify by ancestor, may skip levels, and report ambiguity.
/// Names are matched without regard to case.
#[test]
fn qualified_lookup() -> TestResult {
    let record = layout("01 R. 05 G1. 10 X PIC X. 05 G2. 10 H. 15 X PIC X.")?;
    assert_eq!(record.find("X"), Err(LookupError::Ambiguous));
    assert_eq!(record.find("R.X"), Err(LookupError::Ambiguous));
    assert_eq!(record.find("G1.H.X"), Err(LookupError::NotFound));
    assert_eq!(record.find("MISSING"), Err(LookupError::NotFound));
    assert_eq!(record.find(""), Err(LookupError::NotFound));
    assert_geometry(
        &record,
        &[
            ("g1.x", (0, 1, 1)),
            ("R.G2.X", (1, 1, 1)),
            ("G2.H.X", (1, 1, 1)),
        ],
    )
}

/// Guards CMP-001: nesting to the deepest COBOL level is handled without recursion.
/// Forty-nine nested levels resolve in one pass.
#[test]
fn deepest_nesting_is_handled() -> TestResult {
    let mut source = String::new();
    for level in 1..49 {
        write!(source, "{level:02} G{level}. ")?;
    }
    source.push_str("49 LEAF PIC X(7).");
    let deep = layout(&source)?;
    assert_eq!(deep.fields().len(), 49);
    assert_geometry(&deep, &[("G1", (0, 7, 7)), ("LEAF", (0, 7, 7))])
}

/// Guards CMP-001: level and redefinition errors carry the line of the offending entry.
/// None of these copybooks can be laid out exactly, so none is guessed at.
#[test]
fn structural_errors_are_located() -> TestResult {
    assert_failures(&[
        (
            "01 R.\n05 A PIC X.\n03 B PIC X.",
            3,
            ParseErrorKind::InconsistentLevel,
        ),
        (
            "01 R.\n05 A.\n10 X PIC X.\n07 B PIC X.",
            4,
            ParseErrorKind::InconsistentLevel,
        ),
        (
            "77 N PIC 9.\n05 X PIC X.",
            2,
            ParseErrorKind::InconsistentLevel,
        ),
        (
            "01 R.\n05 A PIC X.\n05 B PIC X.\n05 C REDEFINES A PIC X.",
            4,
            ParseErrorKind::InvalidRedefines,
        ),
        (
            "01 R.\n05 A PIC X.\n05 C REDEFINES A PIC X(2).",
            3,
            ParseErrorKind::InvalidRedefines,
        ),
        (
            "01 R.\n05 C REDEFINES A PIC X.",
            2,
            ParseErrorKind::InvalidRedefines,
        ),
        (
            "01 R OCCURS 2.\n05 A PIC X.",
            1,
            ParseErrorKind::InvalidOccurs,
        ),
        (
            "01 R.\n05 T OCCURS 99999999 PIC X(100).",
            2,
            ParseErrorKind::RecordTooLarge,
        ),
    ])
}

/// Guards CMP-001: picture, usage and sign conflicts carry the line of the entry.
/// Each combination is invalid COBOL or cannot be laid out exactly.
#[test]
fn type_errors_are_located() -> TestResult {
    assert_failures(&[
        (
            "01 R.\n05 G PIC X.\n10 A PIC X.",
            2,
            ParseErrorKind::UsageConflict,
        ),
        ("01 R.\n05 A.", 2, ParseErrorKind::MissingPicture),
        (
            "01 R.\n05 A PIC X COMP-3.",
            2,
            ParseErrorKind::UsageConflict,
        ),
        (
            "01 R.\n05 A PIC 9 SIGN LEADING.",
            2,
            ParseErrorKind::UsageConflict,
        ),
        (
            "01 R.\n05 A PIC S9 COMP SIGN LEADING.",
            2,
            ParseErrorKind::UsageConflict,
        ),
        (
            "01 R.\n05 A COMP-1 PIC 9.",
            2,
            ParseErrorKind::UsageConflict,
        ),
        (
            "01 R.\n05 A PIC 9(19) COMP.",
            2,
            ParseErrorKind::DigitsOutOfRange,
        ),
        (
            "01 R.\n05 A PIC 9 NATIONAL.",
            2,
            ParseErrorKind::UnsupportedClause,
        ),
    ])
}

/// Guards CMP-001: hostile input is bounded by explicit limits.
/// An entry count past the maximum fails before any layout work is done.
#[test]
fn entry_count_is_bounded() -> TestResult {
    let error = failure(&"05 F PIC X.\n".repeat(MAX_ENTRIES + 1))?;
    assert_eq!(error.kind, ParseErrorKind::TooManyEntries);
    let accepted = layout(&"05 F PIC X.\n".repeat(1000))?;
    assert_eq!(accepted.roots().len(), 1000);
    let last = accepted.fields().last().ok_or("no fields")?;
    assert_eq!(last.offset, 999);
    Ok(())
}

/// Guards CMP-021: parsing is deterministic.
/// The same source always yields an identical layout.
#[test]
fn parsing_is_deterministic() -> TestResult {
    let source = "01 R. 05 A PIC X(3). 05 B REDEFINES A PIC 9(3). 05 T OCCURS 4 PIC S9(3) COMP-3.";
    assert_eq!(layout(source)?, layout(source)?);
    Ok(())
}
