//! Unsigned 256-bit integer for exact comparison of rescaled decimals.
//! Supports only the operations tolerance checks need, each checked against overflow.

/// Number of bits in one 64-bit limb.
/// Used to split a 128-bit word into halves for widening multiplication.
const LIMB_BITS: u32 = 64;

/// Mask selecting the low 64-bit limb of a 128-bit word.
/// Applied before multiplying halves so no partial product can overflow.
const LOW_LIMB: u128 = u128::MAX >> LIMB_BITS;

/// Unsigned integer below two to the power 256, stored as two 128-bit words.
/// Field order makes the derived ordering numeric: the high word decides first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct U256 {
    /// Bits 128 to 255.
    high: u128,
    /// Bits 0 to 127.
    low: u128,
}

impl U256 {
    /// The value zero.
    /// Both words are zero.
    #[cfg(test)]
    pub(crate) const ZERO: Self = Self { high: 0, low: 0 };

    /// Widens a 128-bit value without changing it.
    /// The high word is zero.
    #[cfg(test)]
    pub(crate) const fn from_u128(value: u128) -> Self {
        Self {
            high: 0,
            low: value,
        }
    }

    /// Returns the value as `u128`, or `None` when it needs more than 128 bits.
    /// Used to bring an exact result back into the decimal magnitude.
    pub(crate) const fn to_u128(self) -> Option<u128> {
        if self.high == 0 { Some(self.low) } else { None }
    }

    /// Multiplies two 128-bit values into their exact 256-bit product.
    /// Total: the product of two values below two to the 128 always fits.
    pub(crate) fn product(left: u128, right: u128) -> Self {
        let (left_high, left_low) = (left >> LIMB_BITS, left & LOW_LIMB);
        let (right_high, right_low) = (right >> LIMB_BITS, right & LOW_LIMB);
        let low_low = left_low.wrapping_mul(right_low);
        let (middle, middle_carry) = left_low
            .wrapping_mul(right_high)
            .overflowing_add(left_high.wrapping_mul(right_low));
        let (low, low_carry) = low_low.overflowing_add(middle << LIMB_BITS);
        let high = left_high
            .wrapping_mul(right_high)
            .wrapping_add(middle >> LIMB_BITS)
            .wrapping_add(u128::from(middle_carry) << LIMB_BITS)
            .wrapping_add(u128::from(low_carry));
        Self { high, low }
    }

    /// Multiplies by a 128-bit factor, or returns `None` past 256 bits.
    /// The low word's product is exact; only the high word can overflow.
    pub(crate) fn checked_mul(self, factor: u128) -> Option<Self> {
        let partial = Self::product(self.low, factor);
        let high = self.high.checked_mul(factor)?.checked_add(partial.high)?;
        Some(Self {
            high,
            low: partial.low,
        })
    }

    /// Adds two values, or returns `None` past 256 bits.
    /// The carry out of the low word is folded into the high word.
    pub(crate) fn checked_add(self, other: Self) -> Option<Self> {
        let (low, carry) = self.low.overflowing_add(other.low);
        let high = self
            .high
            .checked_add(other.high)?
            .checked_add(u128::from(carry))?;
        Some(Self { high, low })
    }

    /// Subtracts the smaller value from the larger and returns the distance.
    /// Total, because the operands are ordered before the borrow is taken.
    pub(crate) fn distance(self, other: Self) -> Self {
        let (larger, smaller) = if self >= other {
            (self, other)
        } else {
            (other, self)
        };
        let (low, borrow) = larger.low.overflowing_sub(smaller.low);
        let high = larger
            .high
            .wrapping_sub(smaller.high)
            .wrapping_sub(u128::from(borrow));
        Self { high, low }
    }
}

/// Unit tests for the 256-bit helper.
/// Results are checked against values computed by hand.
#[cfg(test)]
mod tests {
    use super::U256;

    /// Guards CMP-008: the widening product is exact at the extremes.
    /// The square of the largest 128-bit value has a known two-word form.
    #[test]
    fn product_is_exact_at_the_extremes() {
        let square = U256::product(u128::MAX, u128::MAX);
        assert_eq!(
            square,
            U256 {
                high: u128::MAX - 1,
                low: 1
            }
        );
        assert_eq!(U256::product(1 << 64, 1 << 64), U256 { high: 1, low: 0 });
        assert_eq!(U256::product(0, u128::MAX), U256::ZERO);
        assert_eq!(U256::product(12_345, 678), U256::from_u128(8_369_910));
    }

    /// Guards CMP-008: checked operations report overflow instead of wrapping.
    /// A wrapped comparison would accept a difference far outside tolerance.
    #[test]
    fn checked_operations_refuse_to_wrap() {
        let top = U256 {
            high: u128::MAX,
            low: u128::MAX,
        };
        assert_eq!(top.checked_add(U256::from_u128(1)), None);
        assert_eq!(top.checked_mul(2), None);
        assert_eq!(
            U256::from_u128(u128::MAX).checked_add(U256::from_u128(1)),
            Some(U256 { high: 1, low: 0 })
        );
        assert_eq!(
            U256::from_u128(u128::MAX).checked_mul(u128::MAX),
            Some(U256::product(u128::MAX, u128::MAX))
        );
    }

    /// Guards CMP-008: distance is symmetric and borrows across the word boundary.
    /// Ordering compares the high word before the low word.
    #[test]
    fn distance_is_symmetric_and_borrows() {
        let above = U256 { high: 1, low: 0 };
        let below = U256::from_u128(1);
        assert_eq!(above.distance(below), U256::from_u128(u128::MAX));
        assert_eq!(below.distance(above), U256::from_u128(u128::MAX));
        assert!(above > U256::from_u128(u128::MAX));
        assert_eq!(above.distance(above), U256::ZERO);
        assert_eq!(above.to_u128(), None);
        assert_eq!(below.to_u128(), Some(1));
    }
}
