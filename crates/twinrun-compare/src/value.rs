//! Borrowed views of decoded values and the equivalence test between two of them.
//! Views borrow from the decoded records, so reporting a difference copies nothing.

use twinrun_codec::Decimal;
use twinrun_record::{Cell, CellError, DecodedRecord, Slot};

/// One decoded value, borrowed from its record.
/// Unparsed slots are exposed as their raw bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Value<'record> {
    /// An exact number.
    Number(Decimal),
    /// Decoded text.
    Text(&'record str),
    /// Raw bytes of a slot that is not decoded.
    Bytes(&'record [u8]),
    /// An occurrence beyond its `DEPENDING ON` count.
    Absent,
    /// A slot that could not be decoded.
    Invalid(CellError),
}

/// How two values at the same slot differ.
/// Only these outcomes are possible when both records use the same plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mismatch {
    /// Both values are present and valid but not equivalent.
    Value,
    /// One side has the occurrence and the other does not.
    Presence,
    /// One side could not be decoded, or both failed differently.
    Invalid,
    /// The values are of different kinds.
    Kind,
}

/// Builds the view of the cell at `slot` in `record`.
/// Unparsed cells become the slot's raw bytes; a missing range yields empty bytes.
pub(crate) fn view<'record>(
    record: &'record DecodedRecord,
    slot: &Slot,
    cell: Cell,
) -> Value<'record> {
    match cell {
        Cell::Number(number) => Value::Number(number),
        Cell::Text { .. } => Value::Text(record.text(cell).unwrap_or_default()),
        Cell::Unparsed => {
            let end = slot.offset.saturating_add(slot.size);
            Value::Bytes(record.raw().get(slot.offset..end).unwrap_or_default())
        }
        Cell::Absent => Value::Absent,
        Cell::Invalid(error) => Value::Invalid(error),
    }
}

/// Decides whether two values are equivalent, with an optional absolute tolerance.
/// Returns `None` when equivalent; identical decoding failures on both sides count as equivalent.
pub(crate) fn mismatch(
    legacy: Value<'_>,
    target: Value<'_>,
    tolerance: Option<Decimal>,
) -> Option<Mismatch> {
    match (legacy, target) {
        (Value::Number(left), Value::Number(right)) => {
            let within = left == right
                || tolerance
                    .is_some_and(|bound| left.within_absolute(right, bound).unwrap_or(false));
            (!within).then_some(Mismatch::Value)
        }
        (Value::Text(left), Value::Text(right)) => (left != right).then_some(Mismatch::Value),
        (Value::Bytes(left), Value::Bytes(right)) => (left != right).then_some(Mismatch::Value),
        (Value::Absent, Value::Absent) => None,
        (Value::Invalid(left), Value::Invalid(right)) => {
            (left != right).then_some(Mismatch::Invalid)
        }
        (Value::Absent, _) | (_, Value::Absent) => Some(Mismatch::Presence),
        (Value::Invalid(_), _) | (_, Value::Invalid(_)) => Some(Mismatch::Invalid),
        _ => Some(Mismatch::Kind),
    }
}
