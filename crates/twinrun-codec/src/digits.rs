//! Digit primitives shared by the packed and zoned decoders.
//! Provides checked accumulation, sign-nibble decoding and total table lookup.

/// Number of entries in a table indexed by one byte.
/// Any `u8` index is in bounds for a table of this size.
pub(crate) const BYTE_VALUES: usize = 256;

/// Checked positional accumulator over an unsigned integer width.
/// The narrow `u64` form serves common field sizes and `u128` serves the rest.
pub(crate) trait Accumulator: Copy + Into<u128> {
    /// The empty accumulation.
    /// Appending digits to it yields exactly those digits.
    const ZERO: Self;

    /// Shifts the total left by `radix` and adds `value`.
    /// Returns `None` instead of wrapping when the width is exhausted.
    fn append(self, radix: u8, value: u8) -> Option<Self>;
}

impl Accumulator for u64 {
    const ZERO: Self = 0;

    /// Appends within 64 bits, enough for nineteen decimal digits.
    /// Returns `None` instead of wrapping when the width is exhausted.
    fn append(self, radix: u8, value: u8) -> Option<Self> {
        self.checked_mul(Self::from(radix))?
            .checked_add(Self::from(value))
    }
}

impl Accumulator for u128 {
    const ZERO: Self = 0;

    /// Appends within 128 bits, enough for thirty-eight decimal digits.
    /// Returns `None` instead of wrapping when the width is exhausted.
    fn append(self, radix: u8, value: u8) -> Option<Self> {
        self.checked_mul(Self::from(radix))?
            .checked_add(Self::from(value))
    }
}

/// Decodes a sign nibble into `true` for negative and `false` for positive.
/// Accepts the preferred codes C, D and F and the alternates A, B and E.
pub(crate) const fn sign_is_negative(nibble: u8) -> Option<bool> {
    match nibble {
        0xA | 0xC | 0xE | 0xF => Some(false),
        0xB | 0xD => Some(true),
        _ => None,
    }
}

/// Reads the entry for `index` from a table with one entry per byte value.
/// Total by construction, so hot loops pay no bounds check and cannot fault.
#[expect(
    clippy::indexing_slicing,
    reason = "a u8 index is always within a 256-entry table"
)]
pub(crate) fn lookup<T: Copy>(table: &[T; BYTE_VALUES], index: u8) -> T {
    table[usize::from(index)]
}

/// Unit tests for the shared digit primitives.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::{Accumulator, sign_is_negative};

    /// Guards CMP-003: sign nibbles decode to the documented polarity.
    /// Digit nibbles zero to nine are rejected as signs.
    #[test]
    fn sign_nibbles_follow_the_documented_polarity() {
        for nibble in [0xA, 0xC, 0xE, 0xF] {
            assert_eq!(sign_is_negative(nibble), Some(false));
        }
        for nibble in [0xB, 0xD] {
            assert_eq!(sign_is_negative(nibble), Some(true));
        }
        for nibble in 0x0..=0x9 {
            assert_eq!(sign_is_negative(nibble), None);
        }
    }

    /// Guards CMP-003: accumulation reports exhaustion instead of wrapping.
    /// A wrapped total would silently corrupt a decoded amount.
    #[test]
    fn accumulators_refuse_to_wrap() {
        assert_eq!(12_u64.append(10, 3), Some(123));
        assert_eq!(u64::MAX.append(10, 0), None);
        assert_eq!(u128::MAX.append(100, 99), None);
        assert_eq!(<u128 as Accumulator>::ZERO.append(100, 42), Some(42));
    }
}
