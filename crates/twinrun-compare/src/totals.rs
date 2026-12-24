//! Control totals: record counts, exact sums per numeric field and an order-insensitive hash.
//! A one-pass, fixed-memory first check that runs before any alignment.

use twinrun_codec::Decimal;
use twinrun_record::{Cell, DecodedRecord, Decoder, Plan};

use crate::error::CompareError;

/// FNV-1a 64-bit offset basis.
/// Starting state of the per-record byte hash.
const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;

/// FNV-1a 64-bit prime.
/// Multiplier applied after each byte.
const FNV_PRIME: u64 = 0x0100_0000_01B3;

/// Hashes the bytes of one record and mixes the result.
/// FNV-1a spreads every byte; the final mix spreads the bits before records are summed.
fn record_hash(bytes: &[u8]) -> u64 {
    let hash = bytes.iter().fold(FNV_OFFSET, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    });
    let mixed = (hash ^ (hash >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

/// Totals accumulated over every record of one input.
/// Totals depend only on the multiset of records, not on their order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlTotals {
    /// Number of records added.
    records: u64,
    /// Exact sum of each numeric slot; `None` for slots that are not numeric.
    sums: Vec<Option<Decimal>>,
    /// Number of numeric cells that could not be decoded.
    invalid_numbers: u64,
    /// Wrapping sum of per-record hashes.
    hash: u64,
}

/// Outcome of comparing two sets of control totals.
/// Any difference proves the inputs differ; equal totals do not prove they are equal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotalsComparison {
    /// Whether the record counts are equal.
    pub records_equal: bool,
    /// Slots whose sums differ, in slot order.
    pub differing_sums: Vec<usize>,
    /// Whether the counts of undecodable numeric cells are equal.
    pub invalid_counts_equal: bool,
    /// Whether the order-insensitive record hashes are equal.
    pub hashes_equal: bool,
}

impl TotalsComparison {
    /// Reports whether every total matched.
    /// Matching totals are a fast indication of equality, not proof of it.
    #[must_use]
    pub fn all_equal(&self) -> bool {
        self.records_equal
            && self.differing_sums.is_empty()
            && self.invalid_counts_equal
            && self.hashes_equal
    }
}

impl ControlTotals {
    /// Creates empty totals for records decoded with `plan`.
    /// Every numeric slot gets a sum starting at zero.
    #[must_use]
    pub fn new(plan: &Plan) -> Self {
        let sums = plan
            .slots()
            .iter()
            .map(|slot| match slot.decoder {
                Decoder::Zoned { .. } | Decoder::Packed { .. } | Decoder::Binary { .. } => {
                    Some(Decimal::ZERO)
                }
                Decoder::Text | Decoder::Unparsed => None,
            })
            .collect();
        Self {
            records: 0,
            sums,
            invalid_numbers: 0,
            hash: 0,
        }
    }

    /// Adds one decoded record to the totals.
    /// Fails with `SumOverflow` if a sum leaves the decimal range.
    pub fn add(&mut self, record: &DecodedRecord) -> Result<(), CompareError> {
        self.records = self.records.saturating_add(1);
        self.hash = self.hash.wrapping_add(record_hash(record.raw()));
        for (slot, (sum, cell)) in self.sums.iter_mut().zip(record.cells()).enumerate() {
            let Some(total) = sum else { continue };
            match *cell {
                Cell::Number(value) => {
                    *total = total
                        .checked_add(value)
                        .map_err(|_| CompareError::SumOverflow { slot })?;
                }
                Cell::Invalid(_) => self.invalid_numbers = self.invalid_numbers.saturating_add(1),
                _ => {}
            }
        }
        Ok(())
    }

    /// Returns the number of records added.
    /// The first and cheapest total to compare.
    #[must_use]
    pub const fn records(&self) -> u64 {
        self.records
    }

    /// Returns the sum of the slot at `slot`, or `None` for a non-numeric slot.
    /// Sums are exact: no rounding at any scale.
    #[must_use]
    pub fn sum(&self, slot: usize) -> Option<Decimal> {
        self.sums.get(slot).copied().flatten()
    }

    /// Compares these totals with another input's totals.
    /// Both must come from records decoded with the same plan.
    #[must_use]
    pub fn compare(&self, other: &Self) -> TotalsComparison {
        let differing_sums = self
            .sums
            .iter()
            .zip(&other.sums)
            .enumerate()
            .filter(|(_, (left, right))| left != right)
            .map(|(slot, _)| slot)
            .collect();
        TotalsComparison {
            records_equal: self.records == other.records,
            differing_sums,
            invalid_counts_equal: self.invalid_numbers == other.invalid_numbers,
            hashes_equal: self.hash == other.hash,
        }
    }
}
