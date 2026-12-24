//! Business keys copied out of decoded records, and their total order.
//! A key buffer is reused across records, so tracking the previous key does not allocate.

use core::cmp::Ordering;

use twinrun_codec::Decimal;
use twinrun_record::{Cell, DecodedRecord};

use crate::value::Value;

/// One component of a key.
/// Text components refer to the owning buffer's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    /// A numeric component.
    Number(Decimal),
    /// A text component, as a range of the buffer's text.
    Text {
        /// Start of the text.
        start: usize,
        /// End of the text.
        end: usize,
    },
}

/// A record's key, owned so it can outlive the record it came from.
/// Numbers order numerically and text by Unicode scalar value; numbers sort before text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyBuffer {
    /// Components in key order.
    parts: Vec<Part>,
    /// Text of every text component, concatenated.
    text: String,
}

impl KeyBuffer {
    /// Replaces the contents with the key of `record`, read from `slots`.
    /// Returns `false`, leaving the buffer partly filled, when a key cell is not a number or text.
    pub(crate) fn load(&mut self, record: &DecodedRecord, slots: &[usize]) -> bool {
        self.parts.clear();
        self.text.clear();
        for &slot in slots {
            let part = match record.cells().get(slot) {
                Some(&Cell::Number(number)) => Part::Number(number),
                Some(&cell @ Cell::Text { .. }) => {
                    let start = self.text.len();
                    self.text.push_str(record.text(cell).unwrap_or_default());
                    Part::Text {
                        start,
                        end: self.text.len(),
                    }
                }
                _ => return false,
            };
            self.parts.push(part);
        }
        true
    }

    /// Iterates over the key's components as borrowed values.
    /// Used to show the key of a reported difference.
    pub fn values(&self) -> impl Iterator<Item = Value<'_>> {
        self.parts.iter().map(|part| match *part {
            Part::Number(number) => Value::Number(number),
            Part::Text { start, end } => Value::Text(self.text.get(start..end).unwrap_or_default()),
        })
    }

    /// Compares two keys component by component.
    /// A shorter key that is a prefix of a longer one sorts first.
    pub(crate) fn compare(&self, other: &Self) -> Ordering {
        for (left, right) in self.parts.iter().zip(&other.parts) {
            let order = match (*left, *right) {
                (Part::Number(a), Part::Number(b)) => a.cmp(&b),
                (Part::Number(_), Part::Text { .. }) => Ordering::Less,
                (Part::Text { .. }, Part::Number(_)) => Ordering::Greater,
                (
                    Part::Text { start, end },
                    Part::Text {
                        start: other_start,
                        end: other_end,
                    },
                ) => {
                    let a = self.text.get(start..end).unwrap_or_default();
                    a.cmp(other.text.get(other_start..other_end).unwrap_or_default())
                }
            };
            if order != Ordering::Equal {
                return order;
            }
        }
        self.parts.len().cmp(&other.parts.len())
    }
}
