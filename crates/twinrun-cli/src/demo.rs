//! The `demo` command: writes a synthetic copybook and two record files with known defects.
//! Gives a first-time user something real to compare without any production data.

use std::fs;
use std::io::Write;
use std::path::Path;

use twinrun_codec::CodePage;

use crate::args::Parsed;
use crate::error::{CliError, environment};

/// Number of records in each demo file.
/// Enough for every injected defect to appear many times.
const RECORDS: u64 = 1000;

/// The demo copybook, in fixed format with a comment line.
/// Every value in the demo files is generated; none is real.
const COPYBOOK: &str = concat!(
    "      * TWINRUN DEMO ACCOUNT RECORD. SYNTHETIC DATA ONLY.\n",
    "       01  ACCOUNT-REC.\n",
    "           05  ACCT-ID        PIC 9(6).\n",
    "           05  CUST-NAME      PIC X(10).\n",
    "           05  RATE           PIC S9(3)V99 COMP-3.\n",
    "           05  BALANCE        PIC S9(7)V99 COMP-3.\n",
    "           05  STATUS-CODE    PIC X.\n",
    "           05  RUN-STAMP      PIC X(8).\n",
);

/// One demo record before encoding.
/// Defects are injected by changing fields of the target copy.
#[derive(Debug, Clone)]
struct Row {
    /// Account number, the business key.
    id: u64,
    /// Customer name.
    name: String,
    /// Interest rate in hundredths of a percent.
    rate: u64,
    /// Balance in cents, possibly negative.
    balance: i64,
    /// One-letter status.
    status: char,
    /// Date the file was produced.
    stamp: &'static str,
}

/// Runs the `demo` command: writes the three files into the given directory.
/// Refuses to overwrite existing files, so it never destroys anything.
pub(crate) fn run(parsed: &Parsed, out: &mut dyn Write) -> Result<(), CliError> {
    parsed.check_known(&[])?;
    let directory = match parsed.positional.as_slice() {
        [directory] => Path::new(directory),
        _ => {
            return Err(CliError::Usage(
                "demo takes one argument: the directory to write into".to_owned(),
            ));
        }
    };
    fs::create_dir_all(directory)
        .map_err(|error| environment(&format!("cannot create {}", directory.display()), error))?;
    let legacy = rows("20261224");
    let target = with_defects(&legacy);
    write_new(&directory.join("ACCOUNT.cpy"), COPYBOOK.as_bytes())?;
    write_new(&directory.join("legacy.dat"), &encode_all(&legacy)?)?;
    write_new(&directory.join("target.dat"), &encode_all(&target)?)?;
    let shown = directory.display();
    let report = format!(
        "Wrote {shown}/ACCOUNT.cpy, {shown}/legacy.dat ({} records) and {shown}/target.dat ({} records).\n\nTry:\n  twinrun layout --copybook {shown}/ACCOUNT.cpy\n  twinrun compare --copybook {shown}/ACCOUNT.cpy --legacy {shown}/legacy.dat --target {shown}/target.dat --key ACCT-ID --codepage CP037 --byte-order big --ignore RUN-STAMP\n",
        legacy.len(),
        target.len()
    );
    out.write_all(report.as_bytes())
        .map_err(|error| environment("cannot write output", error))
}

/// Writes `bytes` to a new file, failing if the file already exists.
/// Existing files are never overwritten.
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), CliError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| {
            environment(
                &format!("cannot create {} (it must not exist yet)", path.display()),
                error,
            )
        })?;
    file.write_all(bytes)
        .map_err(|error| environment(&format!("cannot write {}", path.display()), error))
}

/// Generates the legacy records, every value derived from the key.
/// No random source is used, so every demo is identical.
fn rows(stamp: &'static str) -> Vec<Row> {
    (1..=RECORDS)
        .map(|id| Row {
            id,
            name: format!("CUST{:05}", id.wrapping_mul(37) % 100_000),
            rate: (id % 900).saturating_add(10),
            balance: i64::try_from(id.wrapping_mul(7919) % 10_000_000)
                .unwrap_or(0)
                .saturating_sub(5_000_000),
            status: if id.is_multiple_of(2) { 'A' } else { 'C' },
            stamp,
        })
        .collect()
}

/// Copies the legacy records and injects five defects into the copy.
/// Rounding, decimal point, case, lost records and blank status; the run stamp also changes.
fn with_defects(legacy: &[Row]) -> Vec<Row> {
    legacy
        .iter()
        .filter(|row| !row.id.is_multiple_of(17))
        .map(|row| {
            let mut changed = row.clone();
            changed.stamp = "20261225";
            if row.id.is_multiple_of(7) {
                changed.balance = changed.balance.saturating_sub(1);
            }
            if row.id.is_multiple_of(11) {
                changed.rate = changed.rate.saturating_mul(100);
            }
            if row.id.is_multiple_of(13) {
                changed.name = changed.name.to_lowercase();
            }
            if row.id.is_multiple_of(19) {
                changed.status = ' ';
            }
            changed
        })
        .collect()
}

/// Encodes every record and concatenates them into one file image.
/// Fails only if a character is missing from the code page, which the generator rules out.
fn encode_all(rows: &[Row]) -> Result<Vec<u8>, CliError> {
    let mut bytes = Vec::new();
    for row in rows {
        let text = |value: &str| {
            CodePage::Cp037
                .encode(value)
                .map_err(|error| CliError::Internal(error.to_string()))
        };
        bytes.extend(text(&format!("{:06}{:<10}", row.id, row.name))?);
        bytes.extend(packed(row.rate.cast_signed(), 5));
        bytes.extend(packed(row.balance, 9));
        bytes.extend(text(&format!("{}{}", row.status, row.stamp))?);
    }
    Ok(bytes)
}

/// Packs a signed integer into a packed decimal of `digits` digits.
/// Digits beyond the field are dropped, which the generator's ranges rule out.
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
