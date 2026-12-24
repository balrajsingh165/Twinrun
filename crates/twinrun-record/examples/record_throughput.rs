//! Throughput probe for record decoding at the shape of the PRD comparison target.
//! Decodes 500-byte records of 40 fields: 20 text, 10 packed and 10 zoned numbers.
//! Run with `cargo run --release --locked --example record_throughput -p twinrun-record`.

use std::error::Error;
use std::fmt::{self, Write as _};
use std::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

use twinrun_codec::{ByteOrder, CodePage};
use twinrun_copybook::{SourceFormat, parse};
use twinrun_record::{Cell, DecodedRecord, Options, Plan, Scope};

/// Number of distinct records in the workload.
/// Cycled through so the probe is not measuring one hot record.
const DISTINCT_RECORDS: usize = 1024;

/// Number of records decoded by the probe.
/// Large enough to dominate timer resolution and warm-up.
const RECORD_COUNT: usize = 400_000;

/// Builds copybook source for 40 fields totalling 500 bytes.
/// Twenty `X(15)`, ten `S9(11)V99 COMP-3` and ten `9(13)` display fields.
fn copybook() -> Result<String, fmt::Error> {
    let mut source = String::from("01 REC.\n");
    for index in 0..20 {
        writeln!(source, "05 TEXT-{index} PIC X(15).")?;
    }
    for index in 0..10 {
        writeln!(source, "05 AMOUNT-{index} PIC S9(11)V99 COMP-3.")?;
    }
    for index in 0..10 {
        writeln!(source, "05 NUMBER-{index} PIC 9(13).")?;
    }
    Ok(source)
}

/// Builds one valid record whose values vary with `seed`.
/// Independent of the decoder: text is encoded, numbers are packed by hand.
fn record(seed: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut bytes = Vec::with_capacity(500);
    for index in 0..20 {
        bytes.extend(CodePage::Cp037.encode(&format!("NAME {:010}", seed.wrapping_add(index)))?);
    }
    for index in 0..10 {
        let digits = format!(
            "{:013}",
            seed.wrapping_mul(7919).wrapping_add(index) % 10_000_000_000_000
        );
        let mut nibbles: Vec<u8> = digits
            .bytes()
            .map(|digit| digit.wrapping_sub(b'0'))
            .collect();
        nibbles.push(if index % 2 == 0 { 0xC } else { 0xD });
        bytes.extend(nibbles.chunks(2).map(|pair| {
            pair.iter().fold(0_u8, |byte, &nibble| {
                byte.wrapping_mul(16).wrapping_add(nibble)
            })
        }));
    }
    for index in 0..10 {
        bytes.extend(CodePage::Cp037.encode(&format!("{:013}", seed.wrapping_add(index)))?);
    }
    Ok(bytes)
}

/// Decodes the workload and prints records and fields per second.
/// Fails if any cell is invalid, so a fast but wrong decoder cannot pass unnoticed.
fn main() -> Result<(), Box<dyn Error>> {
    let layout = parse(&copybook()?, SourceFormat::Free)?;
    let root = *layout.roots().first().ok_or("no record")?;
    let plan = Plan::new(
        &layout,
        Scope::Record(root),
        &Options::new(CodePage::Cp037, ByteOrder::BigEndian),
    )?;
    let records: Vec<Vec<u8>> = (0..DISTINCT_RECORDS)
        .map(record)
        .collect::<Result<_, _>>()?;
    let mut decoded = DecodedRecord::new();
    let mut invalid = 0_usize;
    let start = Instant::now();
    for record in records.iter().cycle().take(RECORD_COUNT) {
        plan.decode(black_box(record), &mut decoded)?;
        invalid = invalid.wrapping_add(
            decoded
                .cells()
                .iter()
                .filter(|cell| matches!(cell, Cell::Invalid(_)))
                .count(),
        );
    }
    let nanoseconds = start.elapsed().as_nanos().max(1);
    if invalid > 0 {
        return Err(format!("{invalid} cells failed to decode").into());
    }
    let per_second = u128::try_from(RECORD_COUNT)?
        .saturating_mul(1_000_000_000)
        .checked_div(nanoseconds)
        .unwrap_or(0);
    let mut stdout = io::stdout().lock();
    writeln!(
        stdout,
        "record length: {} bytes, fields: {}",
        plan.record_length(),
        plan.slots().len()
    )?;
    writeln!(stdout, "records decoded: {per_second} per second")?;
    writeln!(
        stdout,
        "fields decoded: {} per second",
        per_second.saturating_mul(u128::try_from(plan.slots().len())?)
    )?;
    Ok(())
}
