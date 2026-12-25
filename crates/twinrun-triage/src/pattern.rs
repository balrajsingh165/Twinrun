//! Classifies how two values differ into a small set of named patterns.
//! Patterns are computed from the values alone, so the same pair always gets the same pattern.

use twinrun_codec::{Decimal, MAX_SCALE};
use twinrun_compare::{Mismatch, Value};
use twinrun_record::CellError;

/// Largest power of ten tried when looking for a misplaced decimal point.
/// Six places covers every implied-point error seen in practice in money and rate fields.
const MAX_SHIFT: u8 = 6;

/// Which value is larger, or which side lacks a value.
/// Used by several patterns to keep opposite errors in separate clusters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Direction {
    /// The target value is larger, or only the target has a value.
    TargetHigher,
    /// The target value is smaller, or only the legacy side has a value.
    TargetLower,
}

/// How two numbers differ.
/// Ordered from the most specific explanation to the least.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NumericPattern {
    /// The gap is exactly one unit in the field's last decimal place: typically a rounding mode.
    LastPlace(Direction),
    /// The values have the same magnitude and opposite signs.
    SignFlipped,
    /// Same sign, and one magnitude is the other times a power of ten: a misplaced decimal point.
    Shifted {
        /// Which side has the larger magnitude.
        direction: Direction,
        /// Number of decimal places between the two values.
        places: u8,
    },
    /// Any other gap.
    Other(Direction),
}

/// How two texts differ.
/// Ordered from the most specific explanation to the least.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TextPattern {
    /// The texts differ only in trailing spaces.
    TrailingSpaces,
    /// The texts differ only in leading or trailing spaces.
    Padding,
    /// The texts differ only in letter case.
    Case,
    /// The legacy text is blank and the target text is not.
    LegacyBlank,
    /// The target text is blank and the legacy text is not.
    TargetBlank,
    /// Any other difference.
    Other,
}

/// The pattern of one field-level difference.
/// Part of a cluster's signature together with the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Pattern {
    /// Two numbers that differ.
    Numeric(NumericPattern),
    /// Two texts that differ.
    Text(TextPattern),
    /// Two runs of unparsed bytes that differ.
    Bytes,
    /// Only one side has the occurrence.
    Presence(Direction),
    /// The legacy side failed to decode with this error; the target did not, or failed differently.
    LegacyInvalid(CellError),
    /// The target side failed to decode with this error; the legacy side decoded.
    TargetInvalid(CellError),
    /// The values are of different kinds.
    Kind,
}

/// Classifies a field-level difference into a pattern.
/// `scale` is the field's declared number of decimal places, when it is numeric.
pub(crate) fn classify(
    mismatch: Mismatch,
    legacy: Value<'_>,
    target: Value<'_>,
    scale: Option<u8>,
) -> Pattern {
    match (mismatch, legacy, target) {
        (Mismatch::Presence, Value::Absent, _) => Pattern::Presence(Direction::TargetHigher),
        (Mismatch::Presence, _, _) => Pattern::Presence(Direction::TargetLower),
        (Mismatch::Invalid, Value::Invalid(error), _) => Pattern::LegacyInvalid(error),
        (Mismatch::Invalid, _, Value::Invalid(error)) => Pattern::TargetInvalid(error),
        (_, Value::Number(left), Value::Number(right)) => {
            Pattern::Numeric(numeric(left, right, scale))
        }
        (_, Value::Text(left), Value::Text(right)) => Pattern::Text(text(left, right)),
        (_, Value::Bytes(_), Value::Bytes(_)) => Pattern::Bytes,
        _ => Pattern::Kind,
    }
}

/// Classifies two different numbers.
/// Tries last-place, sign and decimal-point explanations before falling back to direction.
fn numeric(legacy: Decimal, target: Decimal, scale: Option<u8>) -> NumericPattern {
    let direction = if target > legacy {
        Direction::TargetHigher
    } else {
        Direction::TargetLower
    };
    let gap = target.difference(legacy).map(|value| {
        if value.is_negative() {
            value.negate()
        } else {
            value
        }
    });
    let unit = scale.and_then(|places| Decimal::new(false, 1, places.min(MAX_SCALE)).ok());
    if gap.is_ok_and(|value| Some(value) == unit) {
        return NumericPattern::LastPlace(direction);
    }
    if legacy == target.negate() {
        return NumericPattern::SignFlipped;
    }
    if legacy.is_negative() != target.is_negative() {
        return NumericPattern::Other(direction);
    }
    let absolute = |value: Decimal| {
        if value.is_negative() {
            value.negate()
        } else {
            value
        }
    };
    let (legacy_size, target_size) = (absolute(legacy), absolute(target));
    let (grows, small, large) = if target_size > legacy_size {
        (Direction::TargetHigher, legacy_size, target_size)
    } else {
        (Direction::TargetLower, target_size, legacy_size)
    };
    (1..=MAX_SHIFT)
        .find(|&places| shift(small, places) == Some(large))
        .map_or(NumericPattern::Other(direction), |places| {
            NumericPattern::Shifted {
                direction: grows,
                places,
            }
        })
}

/// Multiplies `value` by ten to the power `places`, exactly.
/// Returns `None` if the result does not fit; zero never shifts to a different value.
fn shift(value: Decimal, places: u8) -> Option<Decimal> {
    if value == Decimal::ZERO {
        return None;
    }
    let scale = value.scale();
    if scale >= places {
        return Decimal::new(
            value.is_negative(),
            value.magnitude(),
            scale.saturating_sub(places),
        )
        .ok();
    }
    let factor = 10_u128.checked_pow(u32::from(places.saturating_sub(scale)))?;
    let magnitude = value.magnitude().checked_mul(factor)?;
    Decimal::new(value.is_negative(), magnitude, 0).ok()
}

/// Classifies two different texts.
/// Whitespace and case explanations come before blank-side and other differences.
fn text(legacy: &str, target: &str) -> TextPattern {
    if legacy.trim_end() == target.trim_end() {
        TextPattern::TrailingSpaces
    } else if legacy.trim() == target.trim() {
        TextPattern::Padding
    } else if legacy.to_lowercase() == target.to_lowercase() {
        TextPattern::Case
    } else if legacy.trim().is_empty() {
        TextPattern::LegacyBlank
    } else if target.trim().is_empty() {
        TextPattern::TargetBlank
    } else {
        TextPattern::Other
    }
}

/// Unit tests for difference patterns.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::{Direction, NumericPattern, TextPattern, numeric, text};
    use twinrun_codec::Decimal;

    /// Parses test text that is known to be valid.
    /// Keeps the assertions below readable.
    fn dec(value: &str) -> Decimal {
        value.parse().expect("valid decimal")
    }

    /// Guards TRI-001: numeric gaps get the most specific explanation that fits.
    /// Covers rounding, sign, decimal point and plain direction.
    #[test]
    fn numeric_patterns() {
        assert_eq!(
            numeric(dec("825.13"), dec("825.12"), Some(2)),
            NumericPattern::LastPlace(Direction::TargetLower)
        );
        assert_eq!(
            numeric(dec("825.12"), dec("825.13"), Some(2)),
            NumericPattern::LastPlace(Direction::TargetHigher)
        );
        assert_eq!(
            numeric(dec("12.5"), dec("-12.5"), Some(2)),
            NumericPattern::SignFlipped
        );
        let shifted = NumericPattern::Shifted {
            direction: Direction::TargetHigher,
            places: 2,
        };
        assert_eq!(numeric(dec("12.34"), dec("1234"), Some(2)), shifted);
        let shifted = NumericPattern::Shifted {
            direction: Direction::TargetLower,
            places: 3,
        };
        assert_eq!(numeric(dec("-5"), dec("-0.005"), Some(3)), shifted);
        assert_eq!(
            numeric(dec("10"), dec("17"), Some(0)),
            NumericPattern::Other(Direction::TargetHigher)
        );
        assert_eq!(
            numeric(dec("0"), dec("5"), Some(0)),
            NumericPattern::Other(Direction::TargetHigher)
        );
        assert_eq!(
            numeric(dec("1.00"), dec("1.01"), None),
            NumericPattern::Other(Direction::TargetHigher)
        );
    }

    /// Guards TRI-001: text differences are explained by whitespace, case or blank sides first.
    /// Anything else is classed as other.
    #[test]
    fn text_patterns() {
        assert_eq!(text("SMITH ", "SMITH"), TextPattern::TrailingSpaces);
        assert_eq!(text(" SMITH", "SMITH "), TextPattern::Padding);
        assert_eq!(text("Smith", "SMITH"), TextPattern::Case);
        assert_eq!(text("     ", "SMITH"), TextPattern::LegacyBlank);
        assert_eq!(text("SMITH", "     "), TextPattern::TargetBlank);
        assert_eq!(text("SMITH", "SMYTH"), TextPattern::Other);
    }
}
