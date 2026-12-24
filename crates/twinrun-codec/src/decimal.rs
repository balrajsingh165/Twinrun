//! Canonical fixed-point decimal used as the typed comparison value.
//! A value is a sign, a 128-bit magnitude and a scale with trailing zeros removed.
//! One numeric value has exactly one representation, so equality and hashing are exact.

use core::cmp::Ordering;
use core::fmt;
use core::num::NonZero;
use core::str::FromStr;

use crate::error::DecodeError;

/// Largest supported number of fractional digits.
/// Ten raised to this power is the largest power of ten that fits in `u128`.
pub const MAX_SCALE: u8 = 38;

/// Number of entries in the power-of-ten table.
/// One entry for each scale from zero to `MAX_SCALE` inclusive.
const POWER_COUNT: usize = 39;

/// The decimal radix as a non-zero value.
/// Used to build the power table without a fallible division.
const TEN: NonZero<u128> = NonZero::<u128>::MIN.saturating_add(9);

/// Powers of ten indexed by scale, computed at compile time.
/// Entries are non-zero so dividing by one can never fault.
static POWERS_OF_TEN: [NonZero<u128>; POWER_COUNT] = build_powers();

const _: () = assert!(POWERS_OF_TEN[38].get() == 10_u128.pow(38));

/// Builds the power-of-ten table during constant evaluation.
/// Overflow would stop compilation through the assertion that follows the table.
#[expect(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "constant evaluation rejects out-of-bounds indexing and overflow at compile time"
)]
const fn build_powers() -> [NonZero<u128>; POWER_COUNT] {
    let mut table = [NonZero::<u128>::MIN; POWER_COUNT];
    let mut index = 1;
    while index < POWER_COUNT {
        table[index] = table[index - 1].saturating_mul(TEN);
        index += 1;
    }
    table
}

/// Returns ten raised to `scale` for any scale a `Decimal` can hold.
/// The fallback is unreachable because construction rejects larger scales.
pub(crate) fn power_of_ten(scale: u8) -> NonZero<u128> {
    debug_assert!(scale <= MAX_SCALE, "scale exceeds the power table");
    POWERS_OF_TEN
        .get(usize::from(scale))
        .copied()
        .unwrap_or(NonZero::<u128>::MAX)
}

/// Exact signed decimal number in canonical form.
/// Equal numbers are structurally equal, so `12.50` and `12.5` compare and hash alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Decimal {
    /// True when the value is below zero. Zero is never negative.
    negative: bool,
    /// Unscaled absolute value with trailing fractional zeros removed.
    magnitude: u128,
    /// Number of fractional digits remaining after canonicalisation.
    scale: u8,
}

impl Decimal {
    /// The value zero.
    /// It is the only value whose magnitude is zero.
    pub const ZERO: Self = Self {
        negative: false,
        magnitude: 0,
        scale: 0,
    };

    /// Builds a decimal equal to `magnitude` divided by ten to the power `scale`.
    /// Fails with `ScaleTooLarge` when `scale` exceeds `MAX_SCALE`.
    pub fn new(negative: bool, magnitude: u128, scale: u8) -> Result<Self, DecodeError> {
        if scale > MAX_SCALE {
            return Err(DecodeError::ScaleTooLarge {
                scale: usize::from(scale),
            });
        }
        let mut magnitude = magnitude;
        let mut scale = scale;
        while scale > 0 && magnitude.is_multiple_of(10) {
            magnitude /= 10;
            scale = scale.saturating_sub(1);
        }
        Ok(Self {
            negative: negative && magnitude != 0,
            magnitude,
            scale,
        })
    }

    /// Reports whether the value is strictly below zero.
    /// Negative zero does not exist in canonical form.
    #[must_use]
    pub const fn is_negative(self) -> bool {
        self.negative
    }

    /// Returns the unscaled absolute value.
    /// Divide by ten to the power `scale` to obtain the numeric value.
    #[must_use]
    pub const fn magnitude(self) -> u128 {
        self.magnitude
    }

    /// Returns the value with its sign reversed.
    /// Zero stays zero, so canonical form is preserved.
    #[must_use]
    pub const fn negate(self) -> Self {
        Self {
            negative: !self.negative && self.magnitude != 0,
            magnitude: self.magnitude,
            scale: self.scale,
        }
    }

    /// Returns the number of fractional digits in canonical form.
    /// It can be smaller than the scale the value was built with.
    #[must_use]
    pub const fn scale(self) -> u8 {
        self.scale
    }

    /// Splits the magnitude into whole and fractional parts.
    /// Neither part can overflow because the divisor is at least one.
    fn split(self) -> (u128, u128) {
        let power = power_of_ten(self.scale);
        (self.magnitude / power, self.magnitude % power)
    }

    /// Orders two values by absolute size without rescaling the whole magnitude.
    /// Whole parts decide first; fractions are then aligned to the larger scale.
    fn cmp_magnitude(self, other: Self) -> Ordering {
        let (whole, fraction) = self.split();
        let (other_whole, other_fraction) = other.split();
        whole.cmp(&other_whole).then_with(|| {
            let scale = self.scale.max(other.scale);
            let aligned = align_fraction(fraction, self.scale, scale);
            aligned.cmp(&align_fraction(other_fraction, other.scale, scale))
        })
    }
}

/// Rescales a fractional part from `from` digits to `to` digits.
/// The result stays below ten to the power `to`, so it cannot saturate.
fn align_fraction(fraction: u128, from: u8, to: u8) -> u128 {
    debug_assert!(from <= to, "fractions are only widened");
    fraction.saturating_mul(power_of_ten(to.saturating_sub(from)).get())
}

impl Ord for Decimal {
    /// Orders values numerically, independent of how they were written.
    /// Consistent with equality because canonical form is unique per value.
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => self.cmp_magnitude(*other),
            (true, true) => other.cmp_magnitude(*self),
        }
    }
}

impl PartialOrd for Decimal {
    /// Delegates to the total order.
    /// Every pair of decimals is comparable.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Decimal {
    /// Writes the value as plain decimal text without an exponent.
    /// The output parses back to an equal value.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (whole, fraction) = self.split();
        let sign = if self.negative { "-" } else { "" };
        if self.scale == 0 {
            write!(formatter, "{sign}{whole}")
        } else {
            let width = usize::from(self.scale);
            write!(formatter, "{sign}{whole}.{fraction:0width$}")
        }
    }
}

impl FromStr for Decimal {
    type Err = DecodeError;

    /// Parses an optionally signed decimal such as `-00012.50`.
    /// Rejects exponents, separators and surrounding whitespace with `InvalidText`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (negative, body) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text.strip_prefix('+').unwrap_or(text)),
        };
        let (whole, fraction) = body.split_once('.').unwrap_or((body, ""));
        if whole.is_empty() && fraction.is_empty() {
            return Err(DecodeError::InvalidText);
        }
        let magnitude = fold_digits(fold_digits(0, whole)?, fraction)?;
        let scale = u8::try_from(fraction.len()).map_err(|_| DecodeError::ScaleTooLarge {
            scale: fraction.len(),
        })?;
        Self::new(negative, magnitude, scale)
    }
}

/// Appends ASCII digits to `seed` in base ten.
/// Fails with `InvalidText` on a non-digit and `Overflow` past 128 bits.
fn fold_digits(seed: u128, digits: &str) -> Result<u128, DecodeError> {
    let mut total = seed;
    for byte in digits.bytes() {
        let digit = byte.wrapping_sub(b'0');
        if digit > 9 {
            return Err(DecodeError::InvalidText);
        }
        total = total
            .checked_mul(10)
            .and_then(|shifted| shifted.checked_add(u128::from(digit)))
            .ok_or(DecodeError::Overflow)?;
    }
    Ok(total)
}

/// Unit tests for canonical form, ordering and text conversion.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::{Decimal, MAX_SCALE};
    use crate::error::DecodeError;

    /// Parses test text that is known to be valid.
    /// Keeps the assertions below free of repeated conversion noise.
    fn dec(text: &str) -> Decimal {
        text.parse().expect("valid decimal text")
    }

    /// Guards CMP-004: values written differently compare as the same number.
    /// Mirrors the acceptance example of `00012.50` against `12.5`.
    #[test]
    fn equal_numbers_are_structurally_equal() {
        assert_eq!(dec("00012.50"), dec("12.5"));
        assert_eq!(Decimal::new(false, 1250, 2), Decimal::new(false, 125, 1));
        assert_eq!(dec("12.5").scale(), 1);
        assert_eq!(dec("12.5").magnitude(), 125);
    }

    /// Guards CMP-004: zero has one representation regardless of sign or scale.
    /// A negative zero would make equal amounts compare as different.
    #[test]
    fn zero_is_never_negative() {
        assert_eq!(Decimal::new(true, 0, 5), Ok(Decimal::ZERO));
        assert_eq!(dec("-0.000"), Decimal::ZERO);
        assert!(!dec("-0").is_negative());
    }

    /// Guards CMP-004: ordering is numeric across signs and scales.
    /// The list is strictly ascending, so every adjacent pair must compare as less.
    #[test]
    fn ordering_is_numeric() {
        let ascending = [
            "-10", "-1.5", "-1.3", "-0.05", "0", "0.25", "0.3", "2", "2.001", "10",
        ];
        for pair in ascending.windows(2) {
            assert!(dec(pair[0]) < dec(pair[1]), "{} < {}", pair[0], pair[1]);
            assert!(dec(pair[1]) > dec(pair[0]), "{} > {}", pair[1], pair[0]);
        }
    }

    /// Guards CMP-004: ordering stays exact at the limits of the representation.
    /// Rescaling the full magnitude would overflow here, so parts must be compared.
    #[test]
    fn ordering_survives_extreme_values() {
        let huge = Decimal::new(false, u128::MAX, 0).expect("scale zero is valid");
        let tiny = Decimal::new(false, u128::MAX, MAX_SCALE).expect("maximum scale is valid");
        let smallest = Decimal::new(false, 1, MAX_SCALE).expect("maximum scale is valid");
        assert!(tiny < huge);
        assert!(smallest < tiny);
        assert!(Decimal::ZERO < smallest);
    }

    /// Guards CMP-021: text output is deterministic and parses back to the same value.
    /// Fractions keep their leading zeros.
    #[test]
    fn display_round_trips() {
        for text in [
            "0",
            "-0.05",
            "12.5",
            "100",
            "-340282366920938463463374607431768211455",
        ] {
            assert_eq!(dec(text).to_string(), text);
        }
        assert_eq!(dec("+007.2500").to_string(), "7.25");
        assert_eq!(dec(".5").to_string(), "0.5");
        assert_eq!(dec("3.").to_string(), "3");
    }

    /// Guards CMP-004: malformed numeric text is rejected, never guessed at.
    /// Whitespace and exponents are normalisation concerns for the rule layer.
    #[test]
    fn malformed_text_is_rejected() {
        for text in [
            "", "-", "+", ".", "1.2.3", "1e5", " 1", "1 ", "12,5", "--1", "0x10",
        ] {
            assert_eq!(
                text.parse::<Decimal>(),
                Err(DecodeError::InvalidText),
                "{text:?}"
            );
        }
    }

    /// Guards CMP-003: values outside the representation fail loudly.
    /// Covers excess scale on both construction paths and magnitude overflow.
    #[test]
    fn out_of_range_values_are_rejected() {
        assert_eq!(
            Decimal::new(false, 1, 39),
            Err(DecodeError::ScaleTooLarge { scale: 39 })
        );
        let long_fraction = format!("0.{}", "1".repeat(39));
        assert_eq!(
            long_fraction.parse::<Decimal>(),
            Err(DecodeError::ScaleTooLarge { scale: 39 })
        );
        let wide_fraction = format!("0.{}", "9".repeat(39));
        assert_eq!(wide_fraction.parse::<Decimal>(), Err(DecodeError::Overflow));
        let padded = format!("0.{}", "0".repeat(300));
        assert_eq!(
            padded.parse::<Decimal>(),
            Err(DecodeError::ScaleTooLarge { scale: 300 })
        );
        let overflow = "340282366920938463463374607431768211456";
        assert_eq!(overflow.parse::<Decimal>(), Err(DecodeError::Overflow));
    }
}
