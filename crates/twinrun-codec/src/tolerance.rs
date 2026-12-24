//! Exact difference and tolerance checks between two decimals.
//! Operands are aligned to a common scale in 256-bit arithmetic, so no rounding occurs.

use crate::decimal::{Decimal, power_of_ten};
use crate::error::DecodeError;
use crate::wide::U256;

/// A decimal magnitude rescaled to a common scale, with its sign.
/// Intermediate form for exact signed arithmetic across scales.
#[derive(Debug, Clone, Copy)]
struct Aligned {
    /// True when the value is below zero.
    negative: bool,
    /// Magnitude multiplied by ten to the power of the scale increase.
    magnitude: U256,
}

/// Rescales `value` to `scale` fractional digits without loss.
/// Total: a 128-bit magnitude times a power of ten up to the 38th fits in 256 bits.
fn align(value: Decimal, scale: u8) -> Aligned {
    let factor = power_of_ten(scale.saturating_sub(value.scale())).get();
    Aligned {
        negative: value.is_negative(),
        magnitude: U256::product(value.magnitude(), factor),
    }
}

/// Computes `left - right` exactly for two aligned values.
/// Fails with `Overflow` only if the sum of magnitudes exceeds 256 bits.
fn subtract(left: Aligned, right: Aligned) -> Result<Aligned, DecodeError> {
    if left.negative != right.negative {
        let magnitude = left
            .magnitude
            .checked_add(right.magnitude)
            .ok_or(DecodeError::Overflow)?;
        return Ok(Aligned {
            negative: left.negative,
            magnitude,
        });
    }
    let left_is_larger = left.magnitude >= right.magnitude;
    Ok(Aligned {
        negative: left.negative == left_is_larger,
        magnitude: left.magnitude.distance(right.magnitude),
    })
}

/// Rejects a tolerance below zero.
/// A negative bound has no meaning and would silently fail every comparison.
fn check_tolerance(tolerance: Decimal) -> Result<(), DecodeError> {
    if tolerance.is_negative() {
        Err(DecodeError::NegativeTolerance)
    } else {
        Ok(())
    }
}

impl Decimal {
    /// Returns `self - other` exactly, at the larger of the two scales.
    /// Fails with `Overflow` when the result does not fit the 128-bit magnitude.
    pub fn difference(self, other: Self) -> Result<Self, DecodeError> {
        let scale = self.scale().max(other.scale());
        let result = subtract(align(self, scale), align(other, scale))?;
        let magnitude = result.magnitude.to_u128().ok_or(DecodeError::Overflow)?;
        Self::new(result.negative, magnitude, scale)
    }

    /// Returns `self + other` exactly, at the larger of the two scales.
    /// Fails with `Overflow` when the result does not fit the 128-bit magnitude.
    pub fn checked_add(self, other: Self) -> Result<Self, DecodeError> {
        self.difference(other.negate())
    }

    /// Reports whether the values differ by at most `tolerance` in absolute terms.
    /// Fails with `NegativeTolerance` for a bound below zero; exact for every input.
    pub fn within_absolute(self, other: Self, tolerance: Self) -> Result<bool, DecodeError> {
        check_tolerance(tolerance)?;
        let scale = self.scale().max(other.scale()).max(tolerance.scale());
        let gap = subtract(align(self, scale), align(other, scale))?.magnitude;
        Ok(gap <= align(tolerance, scale).magnitude)
    }

    /// Reports whether the gap is at most `tolerance` times the larger magnitude.
    /// Symmetric in its operands; fails with `Overflow` when it cannot decide exactly.
    pub fn within_relative(self, other: Self, tolerance: Self) -> Result<bool, DecodeError> {
        check_tolerance(tolerance)?;
        let scale = self.scale().max(other.scale());
        let (left, right) = (align(self, scale), align(other, scale));
        let gap = subtract(left, right)?.magnitude;
        let larger = left.magnitude.max(right.magnitude);
        let scaled_gap = gap
            .checked_mul(power_of_ten(tolerance.scale()).get())
            .ok_or(DecodeError::Overflow)?;
        let bound = larger
            .checked_mul(tolerance.magnitude())
            .ok_or(DecodeError::Overflow)?;
        Ok(scaled_gap <= bound)
    }
}

/// Unit tests for exact difference and tolerance checks.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use crate::decimal::{Decimal, MAX_SCALE};
    use crate::error::DecodeError;

    /// Parses test text that is known to be valid.
    /// Keeps the assertions below free of repeated conversion noise.
    fn dec(text: &str) -> Decimal {
        text.parse().expect("valid decimal text")
    }

    /// Guards CMP-008: the acceptance example from the requirement holds.
    /// A tolerance of 0.01 passes a gap of 0.005 and fails a gap of 0.02.
    #[test]
    fn absolute_tolerance_matches_the_acceptance_example() {
        let tolerance = dec("0.01");
        assert_eq!(
            dec("10.005").within_absolute(dec("10"), tolerance),
            Ok(true)
        );
        assert_eq!(
            dec("10.02").within_absolute(dec("10"), tolerance),
            Ok(false)
        );
        assert_eq!(dec("10.01").within_absolute(dec("10"), tolerance), Ok(true));
        assert_eq!(
            dec("-0.004").within_absolute(dec("0.004"), tolerance),
            Ok(true)
        );
    }

    /// Guards CMP-008: a zero tolerance accepts only numerically equal values.
    /// Values written with different scales are still equal.
    #[test]
    fn zero_tolerance_means_exact_equality() {
        assert_eq!(
            dec("12.50").within_absolute(dec("12.5"), Decimal::ZERO),
            Ok(true)
        );
        assert_eq!(
            dec("12.51").within_absolute(dec("12.5"), Decimal::ZERO),
            Ok(false)
        );
        assert_eq!(
            dec("825.13").within_absolute(dec("825.12"), dec("0.00")),
            Ok(false)
        );
    }

    /// Guards CMP-008: relative tolerance scales with the larger magnitude.
    /// One percent of 200 is 2, so a gap of 2 passes and 2.01 fails.
    #[test]
    fn relative_tolerance_scales_with_magnitude() {
        let percent = dec("0.01");
        assert_eq!(dec("200").within_relative(dec("198"), percent), Ok(true));
        assert_eq!(dec("198").within_relative(dec("200"), percent), Ok(true));
        assert_eq!(
            dec("200").within_relative(dec("197.99"), percent),
            Ok(false)
        );
        assert_eq!(
            Decimal::ZERO.within_relative(Decimal::ZERO, Decimal::ZERO),
            Ok(true)
        );
        assert_eq!(dec("-5").within_relative(dec("5"), dec("2")), Ok(true));
        assert_eq!(dec("-5").within_relative(dec("5"), dec("1.99")), Ok(false));
    }

    /// Guards CMP-008: differences are exact and signed across scales and signs.
    /// The result is in canonical form.
    #[test]
    fn difference_is_exact_and_signed() {
        assert_eq!(dec("825.13").difference(dec("825.12")), Ok(dec("0.01")));
        assert_eq!(dec("825.12").difference(dec("825.13")), Ok(dec("-0.01")));
        assert_eq!(dec("-1.5").difference(dec("2.25")), Ok(dec("-3.75")));
        assert_eq!(dec("1.5").difference(dec("-2.25")), Ok(dec("3.75")));
        assert_eq!(dec("-2").difference(dec("-5")), Ok(dec("3")));
        assert_eq!(dec("7.10").difference(dec("7.1")), Ok(Decimal::ZERO));
    }

    /// Guards CMP-018: sums are exact across scales and signs, and negation keeps zero canonical.
    /// Control totals depend on exact addition.
    #[test]
    fn addition_and_negation_are_exact() {
        assert_eq!(dec("825.13").checked_add(dec("0.87")), Ok(dec("826")));
        assert_eq!(dec("-1.5").checked_add(dec("1.25")), Ok(dec("-0.25")));
        assert_eq!(dec("0.1").checked_add(dec("0.2")), Ok(dec("0.3")));
        assert_eq!(dec("12.5").negate(), dec("-12.5"));
        assert_eq!(Decimal::ZERO.negate(), Decimal::ZERO);
        assert!(!Decimal::ZERO.negate().is_negative());
        let huge = Decimal::new(false, u128::MAX, 0).expect("scale zero is valid");
        assert_eq!(huge.checked_add(dec("1")), Err(DecodeError::Overflow));
    }

    /// Guards CMP-008: extreme scales are compared exactly or rejected, never rounded.
    /// Aligning the largest magnitude to the largest scale needs more than 128 bits.
    #[test]
    fn extreme_values_are_exact_or_rejected() {
        let huge = Decimal::new(false, u128::MAX, 0).expect("scale zero is valid");
        let tiny = Decimal::new(false, 1, MAX_SCALE).expect("maximum scale is valid");
        assert_eq!(huge.within_absolute(huge, tiny), Ok(true));
        assert_eq!(huge.within_absolute(Decimal::ZERO, tiny), Ok(false));
        assert_eq!(huge.difference(tiny), Err(DecodeError::Overflow));
        let negative_huge = Decimal::new(true, u128::MAX, 0).expect("scale zero is valid");
        assert_eq!(huge.difference(negative_huge), Err(DecodeError::Overflow));
        assert_eq!(huge.within_relative(tiny, tiny), Err(DecodeError::Overflow));
    }

    /// Guards CMP-008: a negative tolerance is a configuration error.
    /// It is reported instead of failing every comparison silently.
    #[test]
    fn negative_tolerance_is_rejected() {
        let negative = dec("-0.01");
        assert_eq!(
            dec("1").within_absolute(dec("1"), negative),
            Err(DecodeError::NegativeTolerance)
        );
        assert_eq!(
            dec("1").within_relative(dec("1"), negative),
            Err(DecodeError::NegativeTolerance)
        );
    }
}
