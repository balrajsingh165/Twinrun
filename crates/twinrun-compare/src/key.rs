//! Business keys copied out of decoded records, and their total order.
//! A key buffer is reused across records, so tracking the previous key does not allocate.

use core::cmp::Ordering;

use twinrun_codec::{CodePage, Decimal};
use twinrun_record::{Cell, DecodedRecord};

use crate::value::Value;

/// Order in which text key components sort.
/// Both inputs of a merge join must be sorted in the same order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum KeyOrder {
    /// By Unicode scalar value, which matches ASCII byte order for ASCII text.
    #[default]
    Unicode,
    /// By byte value in the given EBCDIC code page, as a z/OS sort orders it.
    Collating(CodePage),
}

/// Sort weight of one character under a collating code page.
/// Characters the page lacks sort after every character it has, by scalar value.
fn collating_weight(page: CodePage, character: char) -> (u8, u32) {
    page.encode_char(character)
        .map_or((1, u32::from(character)), |byte| (0, u32::from(byte)))
}

/// Compares two texts under `order`.
/// Bounded by the shorter text; a prefix sorts before a longer text.
fn compare_text(left: &str, right: &str, order: KeyOrder) -> Ordering {
    match order {
        KeyOrder::Unicode => left.cmp(right),
        KeyOrder::Collating(page) => left
            .chars()
            .map(|character| collating_weight(page, character))
            .cmp(
                right
                    .chars()
                    .map(|character| collating_weight(page, character)),
            ),
    }
}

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

    /// Compares two keys component by component, ordering text by `order`.
    /// A shorter key that is a prefix of a longer one sorts first.
    pub(crate) fn compare(&self, other: &Self, order: KeyOrder) -> Ordering {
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
                    let b = other.text.get(other_start..other_end).unwrap_or_default();
                    compare_text(a, b, order)
                }
            };
            if order != Ordering::Equal {
                return order;
            }
        }
        self.parts.len().cmp(&other.parts.len())
    }
}
