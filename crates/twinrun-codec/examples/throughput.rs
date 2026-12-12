//! Throughput probe for the packed decimal and EBCDIC decoders.
//! Decodes a synthetic workload and prints fields and bytes per second.
//! Run with `cargo run --release --example throughput -p twinrun-codec`.

#![expect(
    clippy::arithmetic_side_effects,
    reason = "probe arithmetic runs on bounded synthetic values"
)]

use std::error::Error;
use std::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

use twinrun_codec::{CodePage, decode_packed};

/// Number of packed fields decoded by the probe.
/// Large enough to dominate timer resolution and cache warm-up.
const FIELD_COUNT: u64 = 8_000_000;

/// Width of each packed field in bytes.
/// Eight bytes hold the fifteen digits of a `PIC S9(13)V99 COMP-3` amount.
const FIELD_BYTES: usize = 8;

/// Number of text bytes decoded by the probe.
/// Sized like sixty-four thousand five-hundred-byte records.
const TEXT_BYTES: usize = 32_000_000;

/// Packs the low fifteen digits of `value` with a positive sign.
/// Serves as the workload generator, independent of the decoder under test.
fn pack(value: u64) -> [u8; FIELD_BYTES] {
    let mut field = [0_u8; FIELD_BYTES];
    let mut rest = value % 1_000_000_000_000_000;
    let mut pair = (rest % 10) * 16 + 0xC;
    rest /= 10;
    for slot in field.iter_mut().rev() {
        *slot = u8::try_from(pair).unwrap_or(u8::MAX);
        pair = (rest % 100 / 10) * 16 + rest % 10;
        rest /= 100;
    }
    field
}

/// Converts a count and an elapsed time to a whole rate per second.
/// Integer arithmetic keeps the probe free of floating-point rounding.
fn per_second(count: u128, nanoseconds: u128) -> u128 {
    count * 1_000_000_000 / nanoseconds.max(1)
}

/// Times packed decimal decoding and returns fields per second.
/// A running checksum keeps the optimiser from discarding the work.
fn probe_packed() -> Result<u128, Box<dyn Error>> {
    let fields: Vec<[u8; FIELD_BYTES]> = (0..FIELD_COUNT)
        .map(|index| pack(index.wrapping_mul(7919)))
        .collect();
    let start = Instant::now();
    let mut checksum = 0_u128;
    for field in &fields {
        checksum = checksum.wrapping_add(decode_packed(black_box(field), 2)?.magnitude());
    }
    black_box(checksum);
    Ok(per_second(
        u128::from(FIELD_COUNT),
        start.elapsed().as_nanos(),
    ))
}

/// Times EBCDIC text decoding into a reused buffer and returns bytes per second.
/// The input cycles through every byte value so no table entry is favoured.
fn probe_text() -> u128 {
    let bytes: Vec<u8> = (u8::MIN..=u8::MAX).cycle().take(TEXT_BYTES).collect();
    let mut output = String::with_capacity(TEXT_BYTES * 2);
    let start = Instant::now();
    CodePage::Cp037.decode_into(black_box(&bytes), &mut output);
    black_box(&output);
    per_second(
        u128::try_from(TEXT_BYTES).unwrap_or(u128::MAX),
        start.elapsed().as_nanos(),
    )
}

/// Runs both probes and prints one line for each.
/// Results vary by machine; record the hardware next to any number you quote.
fn main() -> Result<(), Box<dyn Error>> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "packed decimal: {} fields/s", probe_packed()?)?;
    writeln!(stdout, "ebcdic text: {} bytes/s", probe_text())?;
    Ok(())
}
