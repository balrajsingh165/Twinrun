//! Packed decimal (COBOL `COMP-3`) decoding.
//! Each byte holds two decimal digits; the final low nibble holds the sign.

use crate::decimal::Decimal;
use crate::digits::{Accumulator, BYTE_VALUES, lookup, sign_is_negative};
use crate::error::DecodeError;

/// Largest packed field accepted, in bytes.
/// Twenty bytes carry thirty-nine digits, one more than the magnitude can always hold.
pub const MAX_PACKED_BYTES: usize = 20;

/// Largest packed field decoded on the 64-bit path, in bytes.
/// Ten bytes carry nineteen digits, which always fit in `u64`.
const NARROW_PACKED_BYTES: usize = 10;

/// Table marker for a byte whose nibbles are not both decimal digits.
/// No valid digit pair reaches this value because pairs stop at ninety-nine.
const INVALID_PAIR: u8 = u8::MAX;

/// Value of the two digits packed in each possible byte.
/// One load replaces two nibble extractions and two range checks per byte.
static DIGIT_PAIRS: [u8; BYTE_VALUES] = build_digit_pairs();

/// Builds the digit-pair table during constant evaluation.
/// Only bytes with two decimal nibbles receive a value.
#[expect(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::as_conversions,
    reason = "constant evaluation rejects out-of-bounds indexing and overflow at compile time"
)]
const fn build_digit_pairs() -> [u8; BYTE_VALUES] {
    let mut table = [INVALID_PAIR; BYTE_VALUES];
    let mut high: u8 = 0;
    while high < 10 {
        let mut low: u8 = 0;
        while low < 10 {
            table[(high * 16 + low) as usize] = high * 10 + low;
            low += 1;
        }
        high += 1;
    }
    table
}

/// Decodes a packed decimal field with `scale` implied fractional digits.
/// Fails on empty or oversized fields, non-decimal digits and unknown sign nibbles.
pub fn decode_packed(bytes: &[u8], scale: u8) -> Result<Decimal, DecodeError> {
    let (&last, body) = bytes.split_last().ok_or(DecodeError::EmptyField)?;
    if bytes.len() > MAX_PACKED_BYTES {
        return Err(DecodeError::FieldTooLong {
            length: bytes.len(),
            limit: MAX_PACKED_BYTES,
        });
    }
    let negative = sign_is_negative(last % 16).ok_or(DecodeError::InvalidSign { byte: last })?;
    let magnitude = if bytes.len() <= NARROW_PACKED_BYTES {
        fold::<u64>(body, last)?
    } else {
        fold::<u128>(body, last)?
    };
    Decimal::new(negative, magnitude, scale)
}

/// Accumulates the digit pairs of `body` and the single digit of `last`.
/// The loop is bounded by the field length, which the caller has already capped.
fn fold<A: Accumulator>(body: &[u8], last: u8) -> Result<u128, DecodeError> {
    let mut total = A::ZERO;
    for (offset, &byte) in body.iter().enumerate() {
        let pair = lookup(&DIGIT_PAIRS, byte);
        if pair == INVALID_PAIR {
            return Err(DecodeError::InvalidDigit { offset, byte });
        }
        total = total.append(100, pair).ok_or(DecodeError::Overflow)?;
    }
    let digit = last / 16;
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

/// Unit tests for packed decimal decoding.
/// Each test names the requirement it guards.
#[cfg(test)]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "test fixtures are built from small bounded values"
)]
mod tests {
    use super::{MAX_PACKED_BYTES, decode_packed};
    use crate::decimal::Decimal;
    use crate::error::DecodeError;

    /// Packs a value below one hundred thousand into three bytes.
    /// Independent reference encoder for the exhaustive round-trip test.
    fn pack_five_digits(value: u32, sign: u8) -> [u8; 3] {
        let digit = |divisor: u32| u8::try_from(value / divisor % 10).expect("single digit");
        [
            digit(10_000) * 16 + digit(1_000),
            digit(100) * 16 + digit(10),
            digit(1) * 16 + sign,
        ]
    }

    /// Guards CMP-003: signed, unsigned and scaled packed fields decode exactly.
    /// Values are checked against their decimal text.
    #[test]
    fn decodes_reference_values() {
        let cases: [(&[u8], u8, &str); 6] = [
            (&[0x12, 0x34, 0x5C], 2, "123.45"),
            (&[0x12, 0x34, 0x5D], 2, "-123.45"),
            (&[0x12, 0x34, 0x5F], 0, "12345"),
            (&[0x1F], 0, "1"),
            (&[0x0D], 0, "0"),
            (&[0x00, 0x00, 0x7C], 5, "0.00007"),
        ];
        for (bytes, scale, expected) in cases {
            assert_eq!(
                decode_packed(bytes, scale).map(|value| value.to_string()),
                Ok(expected.into())
            );
        }
    }

    /// Guards CMP-003: every five-digit value survives an encode and decode cycle.
    /// Exhaustive over one hundred thousand values and both signs.
    #[test]
    fn round_trips_every_five_digit_value() {
        for value in 0..100_000_u32 {
            let positive = Decimal::new(false, u128::from(value), 0);
            let negative = Decimal::new(true, u128::from(value), 0);
            assert_eq!(decode_packed(&pack_five_digits(value, 0xC), 0), positive);
            assert_eq!(decode_packed(&pack_five_digits(value, 0xD), 0), negative);
        }
    }

    /// Guards CMP-003: fields beyond the 64-bit path decode on the wide path.
    /// Sixteen bytes hold the thirty-one digits of an extended-precision field.
    #[test]
    fn decodes_wide_fields() {
        let mut field = [0x99_u8; 16];
        field[15] = 0x9D;
        let expected: Decimal = format!("-{}", "9".repeat(31))
            .parse()
            .expect("valid decimal");
        assert_eq!(decode_packed(&field, 0), Ok(expected));
        let mut boundary = [0x99_u8; 11];
        boundary[10] = 0x9C;
        let expected: Decimal = "9".repeat(21).parse().expect("valid decimal");
        assert_eq!(decode_packed(&boundary, 0), Ok(expected));
    }

    /// Guards CMP-003: corrupt digits and signs are reported with their position.
    /// A decoder that guessed would hide real data defects.
    #[test]
    fn rejects_corrupt_fields() {
        let digit = |offset, byte| Err(DecodeError::InvalidDigit { offset, byte });
        assert_eq!(decode_packed(&[0x1A, 0x2C], 0), digit(0, 0x1A));
        assert_eq!(decode_packed(&[0xA1, 0x2C], 0), digit(0, 0xA1));
        assert_eq!(decode_packed(&[0x12, 0xAC], 0), digit(1, 0xAC));
        assert_eq!(
            decode_packed(&[0x12, 0x34], 0),
            Err(DecodeError::InvalidSign { byte: 0x34 })
        );
        assert_eq!(
            decode_packed(&[0x40, 0x40], 0),
            Err(DecodeError::InvalidSign { byte: 0x40 })
        );
    }

    /// Guards CMP-003: size and range limits fail with typed errors.
    /// Covers empty input, oversized input, digit overflow and excess scale.
    #[test]
    fn enforces_limits() {
        assert_eq!(decode_packed(&[], 0), Err(DecodeError::EmptyField));
        let oversized = [0x00_u8; MAX_PACKED_BYTES + 1];
        let too_long = DecodeError::FieldTooLong {
            length: 21,
            limit: MAX_PACKED_BYTES,
        };
        assert_eq!(decode_packed(&oversized, 0), Err(too_long));
        let mut nines = [0x99_u8; MAX_PACKED_BYTES];
        nines[MAX_PACKED_BYTES - 1] = 0x9C;
        assert_eq!(decode_packed(&nines, 0), Err(DecodeError::Overflow));
        assert_eq!(
            decode_packed(&[0x1C], 39),
            Err(DecodeError::ScaleTooLarge { scale: 39 })
        );
    }
}
