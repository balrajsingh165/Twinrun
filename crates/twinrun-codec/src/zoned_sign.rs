//! Zoned decimal decoding for every EBCDIC sign position: leading or trailing, embedded or separate.
//! Each form is normalised on the stack to the trailing embedded form and decoded once.

use crate::decimal::Decimal;
use crate::digits::sign_is_negative;
use crate::error::DecodeError;
use crate::zoned::{MAX_ZONED_BYTES, decode_zoned};

/// EBCDIC `+`, the positive separate sign character.
/// The same in every supported code page.
const SEPARATE_PLUS: u8 = 0x4E;

/// EBCDIC `-`, the negative separate sign character.
/// The same in every supported code page.
const SEPARATE_MINUS: u8 = 0x60;

/// Zone of an unsigned EBCDIC digit.
/// Every digit byte except the one carrying an embedded sign has this zone.
const UNSIGNED_ZONE: u8 = 0xF;

/// Preferred positive sign zone, written into the normalised last byte.
/// Decodes as positive like every other positive code.
const POSITIVE_ZONE: u8 = 0xC;

/// Preferred negative sign zone, written into the normalised last byte.
/// Decodes as negative like the alternate negative code.
const NEGATIVE_ZONE: u8 = 0xD;

/// Where the sign of a zoned decimal field is stored.
/// Mirrors the COBOL `SIGN` clause; the default is trailing and embedded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ZonedSign {
    /// In the zone of the last digit.
    TrailingEmbedded,
    /// In the zone of the first digit.
    LeadingEmbedded,
    /// In an extra `+` or `-` byte after the digits.
    TrailingSeparate,
    /// In an extra `+` or `-` byte before the digits.
    LeadingSeparate,
}

/// Decodes a zoned decimal field whose sign is stored at `sign`.
/// Fails on empty or oversized fields, non-digit bytes and invalid sign bytes or zones.
pub fn decode_zoned_signed(
    bytes: &[u8],
    scale: u8,
    sign: ZonedSign,
) -> Result<Decimal, DecodeError> {
    match sign {
        ZonedSign::TrailingEmbedded => decode_zoned(bytes, scale),
        ZonedSign::LeadingEmbedded => decode_leading_embedded(bytes, scale),
        ZonedSign::TrailingSeparate => {
            let (&sign_byte, digits) = bytes.split_last().ok_or(DecodeError::EmptyField)?;
            decode_separate(digits, 0, sign_byte, scale)
        }
        ZonedSign::LeadingSeparate => {
            let (&sign_byte, digits) = bytes.split_first().ok_or(DecodeError::EmptyField)?;
            decode_separate(digits, 1, sign_byte, scale)
        }
    }
}

/// Decodes a field whose sign is in the zone of its first byte.
/// The sign zone is moved to the last byte, whose own zone must be unsigned.
fn decode_leading_embedded(bytes: &[u8], scale: u8) -> Result<Decimal, DecodeError> {
    let &first = bytes.first().ok_or(DecodeError::EmptyField)?;
    if bytes.len() == 1 {
        return decode_zoned(bytes, scale);
    }
    let negative = sign_is_negative(first >> 4).ok_or(DecodeError::InvalidSign { byte: first })?;
    let mut buffer = [0_u8; MAX_ZONED_BYTES];
    let normalised = copy_to(&mut buffer, bytes)?;
    let (head, _) = normalised
        .split_first_mut()
        .ok_or(DecodeError::EmptyField)?;
    *head = (UNSIGNED_ZONE << 4) | (first & 0x0F);
    move_sign_to_last(normalised, negative, bytes.len().saturating_sub(1))?;
    decode_zoned(normalised, scale)
}

/// Decodes unsigned digits `digits` with a separate sign byte.
/// `first_digit_offset` maps digit positions back to offsets in the original field.
fn decode_separate(
    digits: &[u8],
    first_digit_offset: usize,
    sign_byte: u8,
    scale: u8,
) -> Result<Decimal, DecodeError> {
    let negative = match sign_byte {
        SEPARATE_PLUS => false,
        SEPARATE_MINUS => true,
        _ => return Err(DecodeError::InvalidSign { byte: sign_byte }),
    };
    let mut buffer = [0_u8; MAX_ZONED_BYTES];
    let normalised = copy_to(&mut buffer, digits)?;
    let last_offset = first_digit_offset.saturating_add(digits.len().saturating_sub(1));
    move_sign_to_last(normalised, negative, last_offset)?;
    decode_zoned(normalised, scale).map_err(|error| shift_offset(error, first_digit_offset))
}

/// Copies `bytes` into the front of `buffer` and returns the filled part.
/// Fails with `EmptyField` or `FieldTooLong` before anything is copied.
fn copy_to<'buffer>(
    buffer: &'buffer mut [u8; MAX_ZONED_BYTES],
    bytes: &[u8],
) -> Result<&'buffer mut [u8], DecodeError> {
    if bytes.is_empty() {
        return Err(DecodeError::EmptyField);
    }
    let length = bytes.len();
    let filled = buffer.get_mut(..length).ok_or(DecodeError::FieldTooLong {
        length,
        limit: MAX_ZONED_BYTES,
    })?;
    filled.copy_from_slice(bytes);
    Ok(filled)
}

/// Replaces the unsigned zone of the last byte with the given sign.
/// Fails with `InvalidDigit` at `last_offset` when that byte is not an unsigned digit.
fn move_sign_to_last(
    digits: &mut [u8],
    negative: bool,
    last_offset: usize,
) -> Result<(), DecodeError> {
    let (last, _) = digits.split_last_mut().ok_or(DecodeError::EmptyField)?;
    if *last >> 4 != UNSIGNED_ZONE || *last & 0x0F > 9 {
        return Err(DecodeError::InvalidDigit {
            offset: last_offset,
            byte: *last,
        });
    }
    let zone = if negative {
        NEGATIVE_ZONE
    } else {
        POSITIVE_ZONE
    };
    *last = (zone << 4) | (*last & 0x0F);
    Ok(())
}

/// Adds `shift` to the offset carried by a digit error.
/// Keeps reported offsets relative to the original field, including its sign byte.
fn shift_offset(error: DecodeError, shift: usize) -> DecodeError {
    match error {
        DecodeError::InvalidDigit { offset, byte } => DecodeError::InvalidDigit {
            offset: offset.saturating_add(shift),
            byte,
        },
        other => other,
    }
}

/// Unit tests for zoned decimal sign positions.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::{ZonedSign, decode_zoned_signed};
    use crate::decimal::Decimal;
    use crate::error::DecodeError;
    use crate::zoned::MAX_ZONED_BYTES;

    /// Decodes and renders as text for one-line assertions.
    /// Errors are returned unchanged.
    fn text(bytes: &[u8], scale: u8, sign: ZonedSign) -> Result<String, DecodeError> {
        decode_zoned_signed(bytes, scale, sign).map(|value| value.to_string())
    }

    /// Guards CMP-003: every sign position decodes the same value from its own layout.
    /// Each row writes minus one hundred twenty-three and five hundredths.
    #[test]
    fn every_sign_position_decodes() {
        let cases: [(&[u8], ZonedSign); 4] = [
            (&[0xF1, 0xF2, 0xF3, 0xF0, 0xD5], ZonedSign::TrailingEmbedded),
            (&[0xD1, 0xF2, 0xF3, 0xF0, 0xF5], ZonedSign::LeadingEmbedded),
            (
                &[0xF1, 0xF2, 0xF3, 0xF0, 0xF5, 0x60],
                ZonedSign::TrailingSeparate,
            ),
            (
                &[0x60, 0xF1, 0xF2, 0xF3, 0xF0, 0xF5],
                ZonedSign::LeadingSeparate,
            ),
        ];
        for (bytes, sign) in cases {
            assert_eq!(text(bytes, 2, sign), Ok("-123.05".into()), "{sign:?}");
        }
    }

    /// Guards CMP-003: positive signs decode as positive in every position.
    /// Covers the preferred and alternate zones and the `+` separate sign.
    #[test]
    fn positive_signs() {
        assert_eq!(
            text(&[0xC4, 0xF2], 0, ZonedSign::LeadingEmbedded),
            Ok("42".into())
        );
        assert_eq!(
            text(&[0xF4, 0xF2], 0, ZonedSign::LeadingEmbedded),
            Ok("42".into())
        );
        assert_eq!(
            text(&[0x4E, 0xF4, 0xF2], 0, ZonedSign::LeadingSeparate),
            Ok("42".into())
        );
        assert_eq!(
            text(&[0xF4, 0xF2, 0x4E], 1, ZonedSign::TrailingSeparate),
            Ok("4.2".into())
        );
        assert_eq!(
            text(&[0xD7], 0, ZonedSign::LeadingEmbedded),
            Ok("-7".into())
        );
    }

    /// Guards CMP-003: bad signs and digits are reported at their original offsets.
    /// Offsets count the separate sign byte when it comes first.
    #[test]
    fn errors_keep_original_offsets() {
        let digit = |offset, byte| Err(DecodeError::InvalidDigit { offset, byte });
        assert_eq!(
            text(&[0x40, 0xF1], 0, ZonedSign::LeadingEmbedded),
            Err(DecodeError::InvalidSign { byte: 0x40 })
        );
        assert_eq!(
            text(&[0xD1, 0xD2], 0, ZonedSign::LeadingEmbedded),
            digit(1, 0xD2)
        );
        assert_eq!(
            text(&[0xD1, 0xFA, 0xF2], 0, ZonedSign::LeadingEmbedded),
            digit(1, 0xFA)
        );
        assert_eq!(
            text(&[0xF1, 0xF2, 0x40], 0, ZonedSign::TrailingSeparate),
            Err(DecodeError::InvalidSign { byte: 0x40 })
        );
        assert_eq!(
            text(&[0x60, 0xC1, 0xF2], 0, ZonedSign::LeadingSeparate),
            digit(1, 0xC1)
        );
        assert_eq!(
            text(&[0x60, 0xF1, 0xD2], 0, ZonedSign::LeadingSeparate),
            digit(2, 0xD2)
        );
        assert_eq!(
            text(&[0xF1, 0xD2, 0x4E], 0, ZonedSign::TrailingSeparate),
            digit(1, 0xD2)
        );
    }

    /// Guards CMP-003: size limits hold for every sign position.
    /// A separate sign byte does not count towards the digit limit.
    #[test]
    fn limits_hold_for_every_position() {
        for sign in [
            ZonedSign::LeadingEmbedded,
            ZonedSign::TrailingSeparate,
            ZonedSign::LeadingSeparate,
        ] {
            assert_eq!(text(&[], 0, sign), Err(DecodeError::EmptyField), "{sign:?}");
        }
        assert_eq!(
            text(&[0x60], 0, ZonedSign::LeadingSeparate),
            Err(DecodeError::EmptyField)
        );
        let mut widest = vec![0xF9_u8; MAX_ZONED_BYTES];
        widest.insert(0, 0x4E);
        let expected: Decimal = "9".repeat(MAX_ZONED_BYTES).parse().expect("valid decimal");
        assert_eq!(
            decode_zoned_signed(&widest, 0, ZonedSign::LeadingSeparate),
            Ok(expected)
        );
        widest.insert(1, 0xF9);
        let too_long = DecodeError::FieldTooLong {
            length: MAX_ZONED_BYTES + 1,
            limit: MAX_ZONED_BYTES,
        };
        assert_eq!(
            decode_zoned_signed(&widest, 0, ZonedSign::LeadingSeparate),
            Err(too_long)
        );
    }
}
