//! Big-endian binary integer (COBOL `COMP`, `COMP-4`) decoding.
//! Fields are two, four or eight bytes in two's complement form.

use crate::decimal::Decimal;
use crate::error::DecodeError;

/// Width of the widest supported binary field, in bytes.
/// Narrower fields are sign-extended or zero-extended to this width.
const WIDE_BYTES: usize = 8;

/// Whether a binary field is declared with a sign.
/// Mirrors the presence of `S` in the COBOL picture clause.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Signedness {
    /// The field is two's complement and can be negative.
    Signed,
    /// The field holds a non-negative magnitude only.
    Unsigned,
}

/// Decodes a big-endian binary field with `scale` implied fractional digits.
/// Fails on empty fields and on widths other than two, four or eight bytes.
pub fn decode_binary(
    bytes: &[u8],
    signedness: Signedness,
    scale: u8,
) -> Result<Decimal, DecodeError> {
    let &first = bytes.first().ok_or(DecodeError::EmptyField)?;
    if !matches!(bytes.len(), 2 | 4 | 8) {
        return Err(DecodeError::UnsupportedWidth {
            length: bytes.len(),
        });
    }
    let negative = signedness == Signedness::Signed && first >= 0x80;
    let mut wide = [if negative { 0xFF } else { 0x00 }; WIDE_BYTES];
    for (slot, &byte) in wide.iter_mut().rev().zip(bytes.iter().rev()) {
        *slot = byte;
    }
    let magnitude = if negative {
        i64::from_be_bytes(wide).unsigned_abs()
    } else {
        u64::from_be_bytes(wide)
    };
    Decimal::new(negative, u128::from(magnitude), scale)
}

/// Unit tests for binary integer decoding.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::{Signedness, decode_binary};
    use crate::error::DecodeError;

    /// Decodes a field and renders it as decimal text.
    /// Keeps the table-driven assertions below on one line each.
    fn text(bytes: &[u8], signedness: Signedness, scale: u8) -> Result<String, DecodeError> {
        decode_binary(bytes, signedness, scale).map(|value| value.to_string())
    }

    /// Guards CMP-003: signed fields decode as two's complement at every width.
    /// Includes the most negative value of each width, which has no positive twin.
    #[test]
    fn decodes_signed_fields() {
        let cases: [(&[u8], &str); 6] = [
            (&[0x00, 0x7B], "123"),
            (&[0xFF, 0xFE], "-2"),
            (&[0x80, 0x00], "-32768"),
            (&[0x80, 0x00, 0x00, 0x00], "-2147483648"),
            (&[0x7F, 0xFF, 0xFF, 0xFF], "2147483647"),
            (&[0x80, 0, 0, 0, 0, 0, 0, 0], "-9223372036854775808"),
        ];
        for (bytes, expected) in cases {
            assert_eq!(text(bytes, Signedness::Signed, 0), Ok(expected.into()));
        }
    }

    /// Guards CMP-003: unsigned fields never decode as negative.
    /// The same bytes that are negative when signed are large when unsigned.
    #[test]
    fn decodes_unsigned_fields() {
        assert_eq!(
            text(&[0xFF, 0xFE], Signedness::Unsigned, 0),
            Ok("65534".into())
        );
        assert_eq!(
            text(&[0xFF; 4], Signedness::Unsigned, 0),
            Ok("4294967295".into())
        );
        assert_eq!(
            text(&[0xFF; 8], Signedness::Unsigned, 0),
            Ok("18446744073709551615".into())
        );
    }

    /// Guards CMP-003: the implied decimal point is applied to binary fields.
    /// A `PIC S9(7)V99 COMP` field stores cents as an integer.
    #[test]
    fn applies_scale() {
        assert_eq!(
            text(&[0x00, 0x00, 0x30, 0x39], Signedness::Signed, 2),
            Ok("123.45".into())
        );
        assert_eq!(
            text(&[0xFF, 0xFF, 0xCF, 0xC7], Signedness::Signed, 2),
            Ok("-123.45".into())
        );
    }

    /// Guards CMP-003: unsupported widths are rejected, not padded.
    /// A three-byte field signals a layout error upstream.
    #[test]
    fn rejects_unsupported_widths() {
        assert_eq!(
            text(&[], Signedness::Signed, 0),
            Err(DecodeError::EmptyField)
        );
        for length in [1, 3, 5, 6, 7, 9, 16] {
            let field = vec![0_u8; length];
            let expected = Err(DecodeError::UnsupportedWidth { length });
            assert_eq!(text(&field, Signedness::Unsigned, 0), expected);
        }
    }
}
