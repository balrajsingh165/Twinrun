//! Streaming merge join of two key-sorted inputs, with field-by-field comparison of matches.
//! Each input is read once; memory is two records and two keys per side, whatever the file size.

use core::cmp::Ordering;
use core::mem;
use std::io::Read;

use twinrun_codec::Decimal;
use twinrun_record::{DecodedRecord, Decoder, DecodingReader, Plan, StreamError};

use crate::error::{CompareError, Side};
use crate::key::{KeyBuffer, KeyOrder};
use crate::value::{Mismatch, Value, mismatch, view};

/// A source of decoded records, in key order.
/// Implemented for `DecodingReader`; tests and other formats may add their own.
pub trait RecordStream {
    /// Decodes the next record into `output`, returning `false` at the end of input.
    /// Must use the same plan as the comparison it feeds.
    fn next_record(&mut self, output: &mut DecodedRecord) -> Result<bool, StreamError>;
}

impl<R: Read> RecordStream for DecodingReader<'_, R> {
    /// Delegates to `DecodingReader::next_into`.
    /// The reader's plan must be the comparison's plan.
    fn next_record(&mut self, output: &mut DecodedRecord) -> Result<bool, StreamError> {
        self.next_into(output)
    }
}

/// What kind of difference was found.
/// Record-level kinds have no slot; field-level kinds name the slot that differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DifferenceKind {
    /// A legacy record has no target record with the same key.
    Missing,
    /// A target record has no legacy record with the same key.
    Extra,
    /// A record repeats the key of the record before it on the same side.
    DuplicateKey(Side),
    /// A record's key could not be decoded, so it cannot be aligned.
    InvalidKey(Side),
    /// Matched records differ at one slot.
    Field(Mismatch),
}

/// One reported difference, borrowing from the records and keys involved.
/// Valid only during the call to the sink that receives it.
#[derive(Debug, Clone)]
pub struct Difference<'run> {
    /// What kind of difference this is.
    pub kind: DifferenceKind,
    /// One-based position of the legacy record involved, if any.
    pub legacy_record: Option<u64>,
    /// One-based position of the target record involved, if any.
    pub target_record: Option<u64>,
    /// Key of the record or records involved; empty for an invalid key.
    pub key: &'run KeyBuffer,
    /// Slot that differs, for field-level differences.
    pub slot: Option<usize>,
    /// Legacy value at the slot, for field-level differences.
    pub legacy: Option<Value<'run>>,
    /// Target value at the slot, for field-level differences.
    pub target: Option<Value<'run>>,
}

/// Counts from a completed comparison run.
/// Every record of both inputs is accounted for in exactly one count per side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Summary {
    /// Records read from the legacy input.
    pub legacy_records: u64,
    /// Records read from the target input.
    pub target_records: u64,
    /// Pairs of records with equal keys.
    pub matched: u64,
    /// Matched pairs that differ in at least one compared slot.
    pub matched_different: u64,
    /// Legacy records with no matching target record.
    pub missing: u64,
    /// Target records with no matching legacy record.
    pub extra: u64,
    /// Legacy records that repeat the previous key.
    pub legacy_duplicates: u64,
    /// Target records that repeat the previous key.
    pub target_duplicates: u64,
    /// Legacy records whose key could not be decoded.
    pub legacy_invalid_keys: u64,
    /// Target records whose key could not be decoded.
    pub target_invalid_keys: u64,
    /// Field-level differences across all matched pairs.
    pub field_differences: u64,
    /// Slots that failed to decode identically on both sides: equivalent, but not verified.
    pub invalid_on_both: u64,
}

/// A configured comparison: plan, key and per-slot rules.
/// Build once and run against any number of input pairs decoded with the same plan.
#[derive(Debug, Clone)]
pub struct Comparison<'plan> {
    /// Plan both inputs are decoded with.
    plan: &'plan Plan,
    /// Key slots, in key order.
    key: Vec<usize>,
    /// Whether each slot is part of the key.
    is_key: Vec<bool>,
    /// Absolute tolerance per slot.
    tolerance: Vec<Option<Decimal>>,
    /// Whether each slot is excluded from comparison.
    ignored: Vec<bool>,
    /// Order both inputs are sorted in.
    order: KeyOrder,
}

impl<'plan> Comparison<'plan> {
    /// Configures a comparison keyed on `key`, a list of slot indices.
    /// Key slots must exist, be distinct, and be neither conditional nor unparsed.
    pub fn new(plan: &'plan Plan, key: Vec<usize>) -> Result<Self, CompareError> {
        if key.is_empty() {
            return Err(CompareError::EmptyKey);
        }
        let count = plan.slots().len();
        let mut is_key = vec![false; count];
        for &slot in &key {
            let usable = plan.slots().get(slot).is_some_and(|candidate| {
                !candidate.is_conditional() && candidate.decoder != Decoder::Unparsed
            });
            let marker = is_key.get_mut(slot).filter(|marked| usable && !**marked);
            *marker.ok_or(CompareError::InvalidKeySlot { slot })? = true;
        }
        Ok(Self {
            plan,
            key,
            is_key,
            tolerance: vec![None; count],
            ignored: vec![false; count],
            order: KeyOrder::Unicode,
        })
    }

    /// Allows numeric values at `slot` to differ by at most `tolerance`.
    /// Fails for a non-numeric, key or unknown slot, or a negative tolerance.
    pub fn with_tolerance(mut self, slot: usize, tolerance: Decimal) -> Result<Self, CompareError> {
        if tolerance.is_negative() {
            return Err(CompareError::NegativeTolerance);
        }
        let numeric = self.plan.slots().get(slot).is_some_and(|candidate| {
            matches!(
                candidate.decoder,
                Decoder::Zoned { .. } | Decoder::Packed { .. } | Decoder::Binary { .. }
            )
        });
        let entry = self
            .tolerance
            .get_mut(slot)
            .filter(|_| numeric && !self.is_key.get(slot).copied().unwrap_or(true));
        *entry.ok_or(CompareError::InvalidSlot { slot })? = Some(tolerance);
        Ok(self)
    }

    /// Declares the order both inputs are sorted in.
    /// Use `KeyOrder::Collating` for files sorted on z/OS, where letters sort before digits.
    #[must_use]
    pub const fn with_key_order(mut self, order: KeyOrder) -> Self {
        self.order = order;
        self
    }

    /// Excludes `slot` from comparison.
    /// Fails for a key or unknown slot; ignored slots must be reported as not verified.
    pub fn ignoring(mut self, slot: usize) -> Result<Self, CompareError> {
        let is_key = self.is_key.get(slot).copied().unwrap_or(true);
        let entry = self.ignored.get_mut(slot).filter(|_| !is_key);
        *entry.ok_or(CompareError::InvalidSlot { slot })? = true;
        Ok(self)
    }

    /// Runs the comparison, sending every difference to `sink` in input order.
    /// Fails if an input cannot be read, is out of key order, or was decoded with another plan.
    pub fn run<L, T, F>(&self, legacy: L, target: T, mut sink: F) -> Result<Summary, CompareError>
    where
        L: RecordStream,
        T: RecordStream,
        F: FnMut(&Difference<'_>),
    {
        let mut summary = Summary::default();
        let mut left = Cursor::new(legacy, Side::Legacy);
        let mut right = Cursor::new(target, Side::Target);
        left.advance(self, &mut summary, &mut sink)?;
        right.advance(self, &mut summary, &mut sink)?;
        while left.live || right.live {
            let order = match (left.live, right.live) {
                (true, true) => left.key.compare(&right.key, self.order),
                (true, false) => Ordering::Less,
                _ => Ordering::Greater,
            };
            match order {
                Ordering::Less => {
                    summary.missing = summary.missing.saturating_add(1);
                    sink(&record_difference(DifferenceKind::Missing, &left, None));
                    left.advance(self, &mut summary, &mut sink)?;
                }
                Ordering::Greater => {
                    summary.extra = summary.extra.saturating_add(1);
                    sink(&record_difference(DifferenceKind::Extra, &right, None));
                    right.advance(self, &mut summary, &mut sink)?;
                }
                Ordering::Equal => {
                    self.compare_pair(&left, &right, &mut summary, &mut sink);
                    left.advance(self, &mut summary, &mut sink)?;
                    right.advance(self, &mut summary, &mut sink)?;
                }
            }
        }
        Ok(summary)
    }

    /// Compares two matched records slot by slot, skipping key and ignored slots.
    /// Reports one difference per differing slot and counts the pair once.
    fn compare_pair<L, T, F>(
        &self,
        left: &Cursor<L>,
        right: &Cursor<T>,
        summary: &mut Summary,
        sink: &mut F,
    ) where
        F: FnMut(&Difference<'_>),
    {
        summary.matched = summary.matched.saturating_add(1);
        let mut differs = false;
        let cells = left.record.cells().iter().zip(right.record.cells());
        for (index, (slot, (&legacy_cell, &target_cell))) in
            self.plan.slots().iter().zip(cells).enumerate()
        {
            if self.is_key.get(index).copied().unwrap_or(true)
                || self.ignored.get(index).copied().unwrap_or(true)
            {
                continue;
            }
            let legacy = view(&left.record, slot, legacy_cell);
            let target = view(&right.record, slot, target_cell);
            let tolerance = self.tolerance.get(index).copied().flatten();
            let kind = match (mismatch(legacy, target, tolerance), legacy) {
                (Some(kind), _) => kind,
                (None, Value::Invalid(_)) => {
                    summary.invalid_on_both = summary.invalid_on_both.saturating_add(1);
                    continue;
                }
                (None, _) => continue,
            };
            differs = true;
            summary.field_differences = summary.field_differences.saturating_add(1);
            sink(&Difference {
                kind: DifferenceKind::Field(kind),
                legacy_record: Some(left.position),
                target_record: Some(right.position),
                key: &left.key,
                slot: Some(index),
                legacy: Some(legacy),
                target: Some(target),
            });
        }
        if differs {
            summary.matched_different = summary.matched_different.saturating_add(1);
        }
    }
}

/// Builds a record-level difference about the current record of `cursor`.
/// `key` overrides the cursor's key, for records whose key could not be decoded.
fn record_difference<'run, S>(
    kind: DifferenceKind,
    cursor: &'run Cursor<S>,
    key: Option<&'run KeyBuffer>,
) -> Difference<'run> {
    let (legacy_record, target_record) = match cursor.side {
        Side::Legacy => (Some(cursor.position), None),
        Side::Target => (None, Some(cursor.position)),
    };
    Difference {
        kind,
        legacy_record,
        target_record,
        key: key.unwrap_or(&cursor.key),
        slot: None,
        legacy: None,
        target: None,
    }
}

/// Read position in one input, with its current record and the previous key.
/// `live` is false once the input is exhausted.
struct Cursor<S> {
    /// The input.
    stream: S,
    /// Which input this is.
    side: Side,
    /// The current record.
    record: DecodedRecord,
    /// Key of the current record.
    key: KeyBuffer,
    /// Key of the previous accepted record, for order and duplicate checks.
    previous: KeyBuffer,
    /// An empty key, used when reporting a record whose key could not be decoded.
    empty: KeyBuffer,
    /// Whether `previous` holds a key.
    has_previous: bool,
    /// Whether `record` holds a record not yet consumed.
    live: bool,
    /// One-based position of the current record.
    position: u64,
}

impl<S: RecordStream> Cursor<S> {
    /// Creates a cursor before the first record of `stream`.
    /// Call `advance` to load the first record.
    fn new(stream: S, side: Side) -> Self {
        Self {
            stream,
            side,
            record: DecodedRecord::new(),
            key: KeyBuffer::default(),
            previous: KeyBuffer::default(),
            empty: KeyBuffer::default(),
            has_previous: false,
            live: false,
            position: 0,
        }
    }

    /// Moves to the next record with a valid, new key, reporting skipped records.
    /// Bounded by the input: every iteration reads one record or stops.
    fn advance<F>(
        &mut self,
        comparison: &Comparison<'_>,
        summary: &mut Summary,
        sink: &mut F,
    ) -> Result<(), CompareError>
    where
        F: FnMut(&Difference<'_>),
    {
        if self.live {
            mem::swap(&mut self.previous, &mut self.key);
            self.has_previous = true;
        }
        loop {
            self.live = self.read_next(comparison, summary)?;
            if !self.live {
                return Ok(());
            }
            if !self.key.load(&self.record, &comparison.key) {
                self.count(summary, true);
                sink(&record_difference(
                    DifferenceKind::InvalidKey(self.side),
                    self,
                    Some(&self.empty),
                ));
                continue;
            }
            match self
                .has_previous
                .then(|| self.previous.compare(&self.key, comparison.order))
            {
                Some(Ordering::Greater) => {
                    return Err(CompareError::Unsorted {
                        side: self.side,
                        record: self.position,
                    });
                }
                Some(Ordering::Equal) => {
                    self.count(summary, false);
                    sink(&record_difference(
                        DifferenceKind::DuplicateKey(self.side),
                        self,
                        None,
                    ));
                }
                _ => return Ok(()),
            }
        }
    }

    /// Reads and decodes the next record, counting it for this side.
    /// Fails if the record was decoded with a different plan.
    fn read_next(
        &mut self,
        comparison: &Comparison<'_>,
        summary: &mut Summary,
    ) -> Result<bool, CompareError> {
        let side = self.side;
        let more = self
            .stream
            .next_record(&mut self.record)
            .map_err(|error| CompareError::Stream { side, error })?;
        if !more {
            return Ok(false);
        }
        if self.record.cells().len() != comparison.plan.slots().len() {
            return Err(CompareError::PlanMismatch { side });
        }
        self.position = self.position.saturating_add(1);
        let total = match side {
            Side::Legacy => &mut summary.legacy_records,
            Side::Target => &mut summary.target_records,
        };
        *total = total.saturating_add(1);
        Ok(true)
    }

    /// Counts a skipped record as an invalid key or a duplicate for this side.
    /// Keeps the summary's per-side accounting complete.
    fn count(&self, summary: &mut Summary, invalid_key: bool) {
        let counter = match (self.side, invalid_key) {
            (Side::Legacy, true) => &mut summary.legacy_invalid_keys,
            (Side::Target, true) => &mut summary.target_invalid_keys,
            (Side::Legacy, false) => &mut summary.legacy_duplicates,
            (Side::Target, false) => &mut summary.target_duplicates,
        };
        *counter = counter.saturating_add(1);
    }
}
