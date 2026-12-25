//! Decodes one record into typed cells by walking a plan's slots in order.
//! Output buffers are reused across records, so steady-state decoding does not allocate.

use twinrun_codec::{
    Decimal, DecodeError, decode_binary_ordered, decode_packed, decode_zoned_signed,
};

use crate::error::RecordError;
use crate::plan::{Decoder, Guard, Plan, Slot};

/// Why a cell holds no value.
/// Field-level problems stay in their cell so the rest of the record is still compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CellError {
    /// The bytes could not be decoded as the layout declares.
    Decode(DecodeError),
    /// The `DEPENDING ON` count is outside the bounds the table declares.
    CountOutOfRange,
    /// The `DEPENDING ON` count could not be read, so presence is unknown.
    CountUnavailable,
}

/// The decoded content of one slot.
/// Text is stored once in the record's text buffer and referenced by range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cell {
    /// A number, exact and canonical.
    Number(Decimal),
    /// Text, as a byte range of `DecodedRecord::text_buffer`.
    Text {
        /// Start of the text in the buffer.
        start: usize,
        /// End of the text in the buffer.
        end: usize,
    },
    /// Bytes that are not decoded, such as national text or floating point.
    Unparsed,
    /// An occurrence beyond the `DEPENDING ON` count, so not part of this record.
    Absent,
    /// The slot could not be decoded.
    Invalid(CellError),
}

/// The cells of one decoded record, one per plan slot and in the same order.
/// Reuse one value across records to avoid allocation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DecodedRecord {
    /// One cell per slot.
    cells: Vec<Cell>,
    /// Text of every text cell, concatenated.
    text: String,
    /// The record's bytes, for byte-wise comparison of unparsed slots.
    raw: Vec<u8>,
}

impl DecodedRecord {
    /// Creates an empty record buffer.
    /// Capacity grows to fit the first record and is then reused.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cells: Vec::new(),
            text: String::new(),
            raw: Vec::new(),
        }
    }

    /// Returns the cells, one per plan slot.
    /// Pair them with `Plan::slots` to know which field each cell belongs to.
    #[must_use]
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Returns the text of a text cell, or `None` for any other cell.
    /// The text is borrowed from the record's buffer.
    #[must_use]
    pub fn text(&self, cell: Cell) -> Option<&str> {
        match cell {
            Cell::Text { start, end } => self.text.get(start..end),
            _ => None,
        }
    }

    /// Returns the buffer holding the text of every text cell.
    /// Text cells refer to ranges of this buffer.
    #[must_use]
    pub fn text_buffer(&self) -> &str {
        &self.text
    }

    /// Returns the bytes of the record as read.
    /// Unparsed slots are compared on these bytes, at the slot's offset and size.
    #[must_use]
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }
}

impl Plan {
    /// Decodes `record` into `output`, replacing its previous contents.
    /// Fails only when the record has the wrong length; field problems become invalid cells.
    pub fn decode(&self, record: &[u8], output: &mut DecodedRecord) -> Result<(), RecordError> {
        if record.len() != self.record_length {
            return Err(RecordError::LengthMismatch {
                expected: self.record_length,
                actual: record.len(),
            });
        }
        output.cells.clear();
        output.text.clear();
        output.raw.clear();
        output.raw.extend_from_slice(record);
        output.cells.reserve(self.slots.len());
        for slot in &self.slots {
            let cell = match slot.guard {
                Some(guard) => match presence(guard, &output.cells) {
                    Ok(true) => self.decode_slot(slot, record, &mut output.text)?,
                    Ok(false) => Cell::Absent,
                    Err(error) => Cell::Invalid(error),
                },
                None => self.decode_slot(slot, record, &mut output.text)?,
            };
            output.cells.push(cell);
        }
        Ok(())
    }

    /// Decodes the bytes of one slot.
    /// Fails only if the slot lies outside the record, which the plan rules out.
    fn decode_slot(
        &self,
        slot: &Slot,
        record: &[u8],
        text: &mut String,
    ) -> Result<Cell, RecordError> {
        let end = slot
            .offset
            .checked_add(slot.size)
            .ok_or(RecordError::Internal)?;
        let bytes = record.get(slot.offset..end).ok_or(RecordError::Internal)?;
        let number = |result: Result<Decimal, DecodeError>| match result {
            Ok(value) => Cell::Number(value),
            Err(error) => Cell::Invalid(CellError::Decode(error)),
        };
        Ok(match slot.decoder {
            Decoder::Text => {
                let start = text.len();
                self.code_page.decode_into(bytes, text);
                Cell::Text {
                    start,
                    end: text.len(),
                }
            }
            Decoder::Zoned { scale, sign } => number(decode_zoned_signed(bytes, scale, sign)),
            Decoder::Packed { scale } => number(decode_packed(bytes, scale)),
            Decoder::Binary { scale, signedness } => number(decode_binary_ordered(
                bytes,
                signedness,
                self.byte_order,
                scale,
            )),
            Decoder::Unparsed => Cell::Unparsed,
        })
    }
}

/// Decides whether a guarded occurrence is present, from the controlling cell.
/// The count must be a whole number within the table's declared bounds.
fn presence(guard: Guard, cells: &[Cell]) -> Result<bool, CellError> {
    let Some(Cell::Number(count)) = cells.get(guard.controller) else {
        return Err(CellError::CountUnavailable);
    };
    if count.is_negative() || count.scale() != 0 {
        return Err(CellError::CountOutOfRange);
    }
    let count = u32::try_from(count.magnitude()).map_err(|_| CellError::CountOutOfRange)?;
    if count < guard.min || count > guard.max {
        return Err(CellError::CountOutOfRange);
    }
    Ok(guard.index < count)
}
