//! Error type shared by every decoder in the crate.
//! Each variant carries enough context to locate the offending byte.

use core::error::Error;
use core::fmt;

/// Reason a field could not be decoded or encoded.
/// Variants hold plain data so callers can count and group them without allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DecodeError {
    /// The field contained no bytes.
    EmptyField,
    /// The field is longer than the encoding supports.
    FieldTooLong {
        /// Observed field size in bytes.
        length: usize,
        /// Largest supported field size in bytes.
        limit: usize,
    },
    /// A digit position held a value that is not a decimal digit.
    InvalidDigit {
        /// Zero-based position of the byte within the field.
        offset: usize,
        /// The byte that failed validation.
        byte: u8,
    },
    /// The sign position held a value that is not a recognised sign.
    InvalidSign {
        /// The byte that carried the sign.
        byte: u8,
    },
    /// The requested number of fractional digits exceeds the supported maximum.
    ScaleTooLarge {
        /// Requested number of fractional digits.
        scale: usize,
    },
    /// The value does not fit in the 128-bit magnitude.
    Overflow,
    /// The binary field width is not two, four or eight bytes.
    UnsupportedWidth {
        /// Observed field size in bytes.
        length: usize,
    },
    /// The character has no byte in the selected code page.
    Unmappable {
        /// The character that could not be encoded.
        character: char,
    },
    /// The text is not an optionally signed decimal number.
    InvalidText,
    /// A tolerance bound is below zero.
    NegativeTolerance,
}

impl fmt::Display for DecodeError {
    /// Writes a single-line description suitable for reports and logs.
    /// The wording is stable so that it can appear in evidence output.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::EmptyField => formatter.write_str("field is empty"),
            Self::FieldTooLong { length, limit } => {
                write!(
                    formatter,
                    "field of {length} bytes exceeds the limit of {limit}"
                )
            }
            Self::InvalidDigit { offset, byte } => {
                write!(
                    formatter,
                    "byte 0x{byte:02X} at offset {offset} is not a decimal digit"
                )
            }
            Self::InvalidSign { byte } => {
                write!(formatter, "byte 0x{byte:02X} does not carry a valid sign")
            }
            Self::ScaleTooLarge { scale } => {
                write!(formatter, "scale {scale} exceeds the supported maximum")
            }
            Self::Overflow => formatter.write_str("value exceeds the 128-bit magnitude"),
            Self::UnsupportedWidth { length } => {
                write!(
                    formatter,
                    "binary field of {length} bytes is not 2, 4 or 8 bytes"
                )
            }
            Self::Unmappable { character } => {
                write!(formatter, "character {character:?} is not in the code page")
            }
            Self::InvalidText => formatter.write_str("text is not a decimal number"),
            Self::NegativeTolerance => formatter.write_str("tolerance is below zero"),
        }
    }
}

impl Error for DecodeError {}
