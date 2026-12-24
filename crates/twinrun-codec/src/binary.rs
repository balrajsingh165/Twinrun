//! Binary integer (COBOL `COMP`, `COMP-4`, `COMP-5`) decoding.
//! Fields are two, four or eight bytes in two's complement form, in either byte order.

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

/// Order of the bytes of a binary field in storage.
/// z/OS writes big-endian; migrated systems on x86 may write little-endian `COMP-5`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ByteOrder {
    /// Most significant byte first, as on IBM Z.
    BigEndian,
    /// Least significant byte first, as on x86 and most ARM systems.
    LittleEndian,
}

/// Decodes a big-endian binary field with `scale` implied fractional digits.
/// Fails on empty fields and on widths other than two, four or eight bytes.
pub fn decode_binary(
    bytes: &[u8],
    signedness: Signedness,
    scale: u8,
) -> Result<Decimal, DecodeError> {
    decode_binary_ordered(bytes, signedness, ByteOrder::BigEndian, scale)
}

/// Decodes a binary field stored in `order` with `scale` implied fractional digits.
/// Fails on empty fields and on widths other than two, four or eight bytes.
pub fn decode_binary_ordered(
    bytes: &[u8],
    signedness: Signedness,
    order: ByteOrder,
    scale: u8,
) -> Result<Decimal, DecodeError> {
    let (&first, &last) = bytes
        .first()
        .zip(bytes.last())
        .ok_or(DecodeError::EmptyField)?;
    if !matches!(bytes.len(), 2 | 4 | 8) {
        return Err(DecodeError::UnsupportedWidth {
            length: bytes.len(),
        });
    }
    let most_significant = match order {
        ByteOrder::BigEndian => first,
        ByteOrder::LittleEndian => last,
    };
    let negative = signedness == Signedness::Signed && most_significant >= 0x80;
    let mut wide = [if negative { 0xFF } else { 0x00 }; WIDE_BYTES];
    match order {
        ByteOrder::BigEndian => fill_from_least_significant(&mut wide, bytes.iter().rev()),
        ByteOrder::LittleEndian => fill_from_least_significant(&mut wide, bytes.iter()),
    }
    let magnitude = if negative {
        i64::from_be_bytes(wide).unsigned_abs()
    } else {
        u64::from_be_bytes(wide)
    };
    Decimal::new(negative, u128::from(magnitude), scale)
}

/// Writes `bytes`, least significant first, into the low end of a big-endian word.
/// Bounded by the shorter of the field and the word; extension bytes are left in place.
fn fill_from_least_significant<'field>(
    wide: &mut [u8; WIDE_BYTES],
    bytes: impl Iterator<Item = &'field u8>,
) {
    for (slot, &byte) in wide.iter_mut().rev().zip(bytes) {
        *slot = byte;
    }
}

/// Unit tests for binary integer decoding.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::{ByteOrder, Signedness, decode_binary, decode_binary_ordered};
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
    /// Guards CMP-003: little-endian fields decode to the same values as big-endian.
    /// Each case is the byte reversal of a big-endian case above.
    #[test]
    fn decodes_little_endian_fields() {
        let cases: [(&[u8], Signedness, &str); 5] = [
            (&[0x7B, 0x00], Signedness::Signed, "123"),
            (&[0xFE, 0xFF], Signedness::Signed, "-2"),
            (&[0xFE, 0xFF], Signedness::Unsigned, "65534"),
            (&[0x00, 0x00, 0x00, 0x80], Signedness::Signed, "-2147483648"),
            (
                &[0, 0, 0, 0, 0, 0, 0, 0x80],
                Signedness::Signed,
                "-9223372036854775808",
            ),
        ];
        for (bytes, signedness, expected) in cases {
            let decoded = decode_binary_ordered(bytes, signedness, ByteOrder::LittleEndian, 0);
            assert_eq!(decoded.map(|value| value.to_string()), Ok(expected.into()));
        }
    }

    /// Guards CMP-003: both byte orders agree on every two-byte pattern.
    /// Exhaustive over all 65,536 values, signed and unsigned.
    #[test]
    fn byte_orders_agree_on_every_two_byte_value() {
        for value in u16::MIN..=u16::MAX {
            for signedness in [Signedness::Signed, Signedness::Unsigned] {
                let big = decode_binary(&value.to_be_bytes(), signedness, 0);
                let little = value.to_le_bytes();
                let little = decode_binary_ordered(&little, signedness, ByteOrder::LittleEndian, 0);
                assert_eq!(big, little, "{value:#06X}");
            }
        }
    }

    /// Guards CMP-003: width checks apply in both byte orders.
    /// A three-byte little-endian field is rejected exactly like a big-endian one.
    #[test]
    fn little_endian_rejects_unsupported_widths() {
        let order = ByteOrder::LittleEndian;
        let empty = decode_binary_ordered(&[], Signedness::Signed, order, 0);
        assert_eq!(empty, Err(DecodeError::EmptyField));
        let three = decode_binary_ordered(&[1, 2, 3], Signedness::Signed, order, 0);
        assert_eq!(three, Err(DecodeError::UnsupportedWidth { length: 3 }));
    }
}
