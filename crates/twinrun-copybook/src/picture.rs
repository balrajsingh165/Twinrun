//! Analysis of COBOL picture strings into a category, digit counts and character positions.
//! Repeat counts are expanded arithmetically, so a large repeat costs no extra work.

use crate::error::ParseErrorKind;

/// Largest number of digits a numeric picture may declare.
/// Matches the precision of `twinrun_codec::Decimal`.
pub const MAX_DIGITS: u32 = 38;

/// Largest number of character positions a picture may declare.
/// Far above any real field; bounds arithmetic before record limits apply.
const MAX_POSITIONS: u32 = 16 * 1024 * 1024;

/// What a picture string declares about its item.
/// Lengths are in character positions, before usage turns them into bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Picture {
    /// Only `9`, with optional leading `S` and one `V`.
    Numeric {
        /// Number of digit positions.
        digits: u32,
        /// Number of digit positions after the implied decimal point.
        scale: u32,
        /// Whether the picture starts with `S`.
        signed: bool,
    },
    /// Only `A`.
    Alphabetic {
        /// Number of character positions.
        length: u32,
    },
    /// `X`, possibly mixed with `A` and `9`.
    Alphanumeric {
        /// Number of character positions.
        length: u32,
    },
    /// Numeric-edited or alphanumeric-edited: insertion, suppression or sign symbols.
    Edited {
        /// Number of character positions, counting `CR` and `DB` as two.
        length: u32,
    },
    /// Only `N` or only `G`: two bytes per character.
    National {
        /// Number of character positions.
        length: u32,
    },
}

/// Running counts of each class of picture symbol.
/// Filled in one pass, then classified.
#[derive(Debug, Default)]
struct Counts {
    /// Digit positions written as `9`.
    nines: u32,
    /// Digit positions after `V`.
    nines_after_point: u32,
    /// Positions written as `X`.
    alphanumeric: u32,
    /// Positions written as `A`.
    alphabetic: u32,
    /// Positions written as `N` or `G`.
    national: u32,
    /// Positions written as editing symbols.
    editing: u32,
    /// Number of `S` symbols.
    signs: u32,
    /// Number of `V` symbols.
    points: u32,
    /// Whether any symbol other than `S` was seen before an `S`.
    sign_not_first: bool,
}

impl Counts {
    /// Adds `repeat` occurrences of `symbol` to the counts.
    /// Fails on unknown symbols and on symbols that are valid but unsupported.
    fn add(&mut self, symbol: Symbol, repeat: u32) -> Result<(), ParseErrorKind> {
        let total = |count: u32| {
            count
                .checked_add(repeat)
                .ok_or(ParseErrorKind::InvalidPicture)
        };
        match symbol {
            Symbol::Nine if self.points > 0 => {
                self.nines = total(self.nines)?;
                self.nines_after_point = total(self.nines_after_point)?;
            }
            Symbol::Nine => self.nines = total(self.nines)?,
            Symbol::X => self.alphanumeric = total(self.alphanumeric)?,
            Symbol::A => self.alphabetic = total(self.alphabetic)?,
            Symbol::National => self.national = total(self.national)?,
            Symbol::Editing(width) => {
                let positions = repeat
                    .checked_mul(width)
                    .ok_or(ParseErrorKind::InvalidPicture)?;
                self.editing = self
                    .editing
                    .checked_add(positions)
                    .ok_or(ParseErrorKind::InvalidPicture)?;
            }
            Symbol::Sign => {
                self.sign_not_first = self.positions() > 0 || self.points > 0;
                self.signs = total(self.signs)?;
            }
            Symbol::Point => self.points = total(self.points)?,
            Symbol::Unsupported => return Err(ParseErrorKind::UnsupportedPicture),
        }
        Ok(())
    }

    /// Returns the number of character positions counted so far.
    /// Saturates, because callers compare the result with `MAX_POSITIONS`.
    fn positions(&self) -> u32 {
        self.nines
            .saturating_add(self.alphanumeric)
            .saturating_add(self.alphabetic)
            .saturating_add(self.national)
            .saturating_add(self.editing)
    }

    /// Turns the counts into a picture category.
    /// Fails when symbols are combined in a way COBOL does not allow or we do not support.
    fn classify(&self) -> Result<Picture, ParseErrorKind> {
        let length = self.positions();
        if length == 0 || length > MAX_POSITIONS || self.points > 1 || self.signs > 1 {
            return Err(ParseErrorKind::InvalidPicture);
        }
        let others = length.saturating_sub(self.national);
        if self.national > 0 {
            return if others == 0 && self.signs == 0 && self.points == 0 {
                Ok(Picture::National { length })
            } else {
                Err(ParseErrorKind::InvalidPicture)
            };
        }
        if self.editing > 0 {
            return self.classify_edited(length);
        }
        if self.alphanumeric == 0 && self.alphabetic == 0 {
            return self.classify_numeric();
        }
        if self.signs > 0 || self.points > 0 {
            return Err(ParseErrorKind::InvalidPicture);
        }
        if self.alphanumeric == 0 && self.nines == 0 {
            Ok(Picture::Alphabetic { length })
        } else {
            Ok(Picture::Alphanumeric { length })
        }
    }

    /// Classifies a picture with only `9`, `S` and `V`.
    /// The sign must come first and the digit count must be within range.
    fn classify_numeric(&self) -> Result<Picture, ParseErrorKind> {
        if self.sign_not_first {
            return Err(ParseErrorKind::InvalidPicture);
        }
        if self.nines == 0 || self.nines > MAX_DIGITS {
            return Err(ParseErrorKind::DigitsOutOfRange);
        }
        Ok(Picture::Numeric {
            digits: self.nines,
            scale: self.nines_after_point,
            signed: self.signs == 1,
        })
    }

    /// Classifies a picture that contains editing symbols.
    /// `S` is not allowed in an edited picture; `V` takes no position.
    fn classify_edited(&self, length: u32) -> Result<Picture, ParseErrorKind> {
        if self.signs > 0 || self.alphabetic > 0 {
            return Err(ParseErrorKind::InvalidPicture);
        }
        Ok(Picture::Edited { length })
    }
}

/// One picture symbol, grouped by how it is counted.
/// Two-letter symbols `CR` and `DB` are a single editing symbol of width two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Symbol {
    /// `9`.
    Nine,
    /// `X`.
    X,
    /// `A`.
    A,
    /// `N` or `G`.
    National,
    /// An insertion, suppression or sign-editing symbol of the given width.
    Editing(u32),
    /// `S`.
    Sign,
    /// `V`.
    Point,
    /// `P`, `E` and other valid symbols that are not supported.
    Unsupported,
}

/// Reads one symbol at the start of `bytes` and returns it with its length in bytes.
/// Returns `None` for a byte that is not a picture symbol.
fn read_symbol(bytes: &[u8]) -> Option<(Symbol, usize)> {
    let first = bytes.first()?.to_ascii_uppercase();
    let second = bytes.get(1).map(u8::to_ascii_uppercase);
    let symbol = match (first, second) {
        (b'C', Some(b'R')) | (b'D', Some(b'B')) => return Some((Symbol::Editing(2), 2)),
        (b'9', _) => Symbol::Nine,
        (b'X', _) => Symbol::X,
        (b'A', _) => Symbol::A,
        (b'N' | b'G', _) => Symbol::National,
        (b'S', _) => Symbol::Sign,
        (b'V', _) => Symbol::Point,
        (b'Z' | b'*' | b'+' | b'-' | b'$' | b',' | b'.' | b'B' | b'0' | b'/', _) => {
            Symbol::Editing(1)
        }
        (b'P' | b'E', _) => Symbol::Unsupported,
        _ => return None,
    };
    Some((symbol, 1))
}

/// Reads an optional `(n)` repeat count at the start of `bytes`.
/// Returns the count and the bytes consumed; a missing count means one.
fn read_repeat(bytes: &[u8]) -> Result<(u32, usize), ParseErrorKind> {
    if bytes.first() != Some(&b'(') {
        return Ok((1, 0));
    }
    let close = bytes
        .iter()
        .position(|&byte| byte == b')')
        .ok_or(ParseErrorKind::InvalidPicture)?;
    let digits = bytes.get(1..close).ok_or(ParseErrorKind::InvalidPicture)?;
    let text = core::str::from_utf8(digits).map_err(|_| ParseErrorKind::InvalidPicture)?;
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ParseErrorKind::InvalidPicture);
    }
    let count: u32 = text.parse().map_err(|_| ParseErrorKind::InvalidPicture)?;
    if count == 0 {
        return Err(ParseErrorKind::InvalidPicture);
    }
    Ok((count, close.saturating_add(1)))
}

/// Parses a picture string such as `S9(7)V99` or `ZZ,ZZ9.99CR`.
/// Bounded by the string length: every iteration consumes at least one byte.
pub(crate) fn parse_picture(text: &str) -> Result<Picture, ParseErrorKind> {
    let mut rest = text.as_bytes();
    let mut counts = Counts::default();
    while !rest.is_empty() {
        let (symbol, width) = read_symbol(rest).ok_or(ParseErrorKind::InvalidPicture)?;
        let after_symbol = rest.get(width..).unwrap_or_default();
        let (repeat, consumed) = read_repeat(after_symbol)?;
        counts.add(symbol, repeat)?;
        rest = after_symbol.get(consumed..).unwrap_or_default();
    }
    counts.classify()
}

/// Unit tests for picture analysis.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::{MAX_DIGITS, Picture, parse_picture};
    use crate::error::ParseErrorKind;

    /// Guards CMP-001: numeric pictures yield digits, scale and sign.
    /// Repeat counts and repeated symbols are equivalent.
    #[test]
    fn numeric_pictures() {
        let numeric = |digits, scale, signed| {
            Ok(Picture::Numeric {
                digits,
                scale,
                signed,
            })
        };
        assert_eq!(parse_picture("S9(11)V99"), numeric(13, 2, true));
        assert_eq!(parse_picture("9999v9"), numeric(5, 1, false));
        assert_eq!(parse_picture("9(4)V9(1)"), numeric(5, 1, false));
        assert_eq!(parse_picture("V99"), numeric(2, 2, false));
        assert_eq!(parse_picture("s9"), numeric(1, 0, true));
    }

    /// Guards CMP-001: text pictures yield their category and length.
    /// A mix of `X`, `A` and `9` is alphanumeric.
    #[test]
    fn text_pictures() {
        assert_eq!(
            parse_picture("X(30)"),
            Ok(Picture::Alphanumeric { length: 30 })
        );
        assert_eq!(
            parse_picture("XXA9"),
            Ok(Picture::Alphanumeric { length: 4 })
        );
        assert_eq!(parse_picture("A(5)"), Ok(Picture::Alphabetic { length: 5 }));
        assert_eq!(parse_picture("N(10)"), Ok(Picture::National { length: 10 }));
        assert_eq!(parse_picture("G(4)"), Ok(Picture::National { length: 4 }));
    }

    /// Guards CMP-001: edited pictures count every position, `CR` and `DB` as two.
    /// `V` takes no position in an edited picture.
    #[test]
    fn edited_pictures() {
        assert_eq!(
            parse_picture("ZZ,ZZ9.99CR"),
            Ok(Picture::Edited { length: 11 })
        );
        assert_eq!(
            parse_picture("$***9V99DB"),
            Ok(Picture::Edited { length: 9 })
        );
        assert_eq!(parse_picture("+9(5)"), Ok(Picture::Edited { length: 6 }));
        assert_eq!(parse_picture("XXBXX/X0"), Ok(Picture::Edited { length: 8 }));
        assert_eq!(parse_picture("99/99/99"), Ok(Picture::Edited { length: 8 }));
    }

    /// Guards CMP-001: malformed pictures are rejected, not approximated.
    /// Covers misplaced or repeated signs and points, bad repeats and unknown symbols.
    #[test]
    fn malformed_pictures_are_rejected() {
        for text in [
            "",
            "9S",
            "S9S9",
            "9V9V9",
            "9()",
            "9(0)",
            "9(5",
            "9(A)",
            "Q",
            "SX",
            "VX",
            "N9",
            "SZ9",
            "X(99999999999)",
        ] {
            assert_eq!(
                parse_picture(text),
                Err(ParseErrorKind::InvalidPicture),
                "{text:?}"
            );
        }
    }

    /// Guards CMP-001: valid symbols that the layout cannot yet honour fail explicitly.
    /// `P` scales values and `E` is floating-point display.
    #[test]
    fn unsupported_symbols_are_explicit() {
        for text in ["99PPP", "PP99", "+9.9E+99"] {
            assert_eq!(
                parse_picture(text),
                Err(ParseErrorKind::UnsupportedPicture),
                "{text:?}"
            );
        }
    }

    /// Guards CMP-001: numeric digit counts are bounded by the decimal precision.
    /// Thirty-eight digits are accepted and thirty-nine are not.
    #[test]
    fn digit_count_is_bounded() {
        let largest = format!("9({MAX_DIGITS})");
        assert!(matches!(
            parse_picture(&largest),
            Ok(Picture::Numeric { digits: 38, .. })
        ));
        assert_eq!(
            parse_picture("9(39)"),
            Err(ParseErrorKind::DigitsOutOfRange)
        );
        assert_eq!(parse_picture("S"), Err(ParseErrorKind::InvalidPicture));
    }
}
