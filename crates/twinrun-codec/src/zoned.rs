//! Zoned decimal (COBOL `DISPLAY` numeric) decoding for EBCDIC data.
//! Each byte holds one digit; the zone of the final byte holds the sign.

use crate::decimal::Decimal;
use crate::digits::{Accumulator, sign_is_negative};
use crate::error::DecodeError;

/// Largest zoned field accepted, in bytes.
/// Thirty-eight digits are the most the 128-bit magnitude always holds.
pub const MAX_ZONED_BYTES: usize = 38;

/// Largest zoned field decoded on the 64-bit path, in bytes.
/// Nineteen digits always fit in `u64`.
const NARROW_ZONED_BYTES: usize = 19;

/// Lowest byte of an unsigned EBCDIC digit.
/// Digits zero to nine occupy this byte and the nine that follow.
const DIGIT_ZERO: u8 = 0xF0;

/// Decodes a zoned decimal field with a trailing embedded sign.
/// Fails on empty or oversized fields, non-digit bytes and unknown sign zones.
pub fn decode_zoned(bytes: &[u8], scale: u8) -> Result<Decimal, DecodeError> {
    let (&last, body) = bytes.split_last().ok_or(DecodeError::EmptyField)?;
    if bytes.len() > MAX_ZONED_BYTES {
        return Err(DecodeError::FieldTooLong {
            length: bytes.len(),
            limit: MAX_ZONED_BYTES,
        });
    }
    let negative = sign_is_negative(last / 16).ok_or(DecodeError::InvalidSign { byte: last })?;
    let magnitude = if bytes.len() <= NARROW_ZONED_BYTES {
        fold::<u64>(body, last)?
    } else {
        fold::<u128>(body, last)?
    };
    Decimal::new(negative, magnitude, scale)
}

/// Accumulates the digits of `body` and the digit nibble of `last`.
/// The loop is bounded by the field length, which the caller has already capped.
fn fold<A: Accumulator>(body: &[u8], last: u8) -> Result<u128, DecodeError> {
    let mut total = A::ZERO;
    for (offset, &byte) in body.iter().enumerate() {
        let digit = byte.wrapping_sub(DIGIT_ZERO);
        if digit > 9 {
            return Err(DecodeError::InvalidDigit { offset, byte });
        }
        total = total.append(10, digit).ok_or(DecodeError::Overflow)?;
    }
    let digit = last % 16;
    if digit > 9 {
        return Err(DecodeError::InvalidDigit {
            offset: body.len(),
            byte: last,
        });
    }
    total
        .append(10, digit)
        .map(Into::into)
        .ok_or(DecodeError::Overflow)
}

/// Unit tests for zoned decimal decoding.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::{MAX_ZONED_BYTES, decode_zoned};
    use crate::decimal::Decimal;
    use crate::error::DecodeError;

    /// Guards CMP-003: signed, unsigned and scaled zoned fields decode exactly.
    /// Values are checked against their decimal text.
    #[test]
    fn decodes_reference_values() {
        let cases: [(&[u8], u8, &str); 6] = [
            (&[0xF1, 0xF2, 0xC3], 0, "123"),
            (&[0xF1, 0xF2, 0xD3], 0, "-123"),
            (&[0xF1, 0xF2, 0xF3], 0, "123"),
            (&[0xF1, 0xF2, 0xF3], 2, "1.23"),
            (&[0xD0], 0, "0"),
            (&[0xF0, 0xF0, 0xF1, 0xF2, 0xF5, 0xC0], 2, "12.5"),
        ];
        for (bytes, scale, expected) in cases {
            assert_eq!(
                decode_zoned(bytes, scale).map(|value| value.to_string()),
                Ok(expected.into())
            );
        }
    }

    /// Guards CMP-003: fields beyond the 64-bit path decode on the wide path.
    /// Covers the first width past the boundary and the maximum width.
    #[test]
    fn decodes_wide_fields() {
        for width in [20, MAX_ZONED_BYTES] {
            let mut field = vec![0xF9_u8; width];
            field[width.saturating_sub(1)] = 0xD9;
            let expected: Decimal = format!("-{}", "9".repeat(width)).parse().expect("valid");
            assert_eq!(decode_zoned(&field, 0), Ok(expected));
        }
    }

    /// Guards CMP-003: corrupt digits and signs are reported with their position.
    /// Spaces and low-values in a numeric field are data defects, not zeros.
    #[test]
    fn rejects_corrupt_fields() {
        let digit = |offset, byte| Err(DecodeError::InvalidDigit { offset, byte });
        assert_eq!(decode_zoned(&[0xC1, 0xF2, 0xF3], 0), digit(0, 0xC1));
        assert_eq!(decode_zoned(&[0xF1, 0xFA, 0xF3], 0), digit(1, 0xFA));
        assert_eq!(decode_zoned(&[0xF1, 0xF2, 0xFA], 0), digit(2, 0xFA));
        assert_eq!(
            decode_zoned(&[0xF1, 0x40], 0),
            Err(DecodeError::InvalidSign { byte: 0x40 })
        );
        assert_eq!(
            decode_zoned(&[0x00], 0),
            Err(DecodeError::InvalidSign { byte: 0x00 })
        );
    }

    /// Guards CMP-003: size and range limits fail with typed errors.
    /// Covers empty input, oversized input and excess scale.
    #[test]
    fn enforces_limits() {
        assert_eq!(decode_zoned(&[], 0), Err(DecodeError::EmptyField));
        let oversized = [0xF0_u8; 39];
        let too_long = DecodeError::FieldTooLong {
            length: 39,
            limit: MAX_ZONED_BYTES,
        };
        assert_eq!(decode_zoned(&oversized, 0), Err(too_long));
        assert_eq!(
            decode_zoned(&[0xF1], 39),
            Err(DecodeError::ScaleTooLarge { scale: 39 })
        );
    }
}
