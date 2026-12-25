//! Errors that stop a comparison run.
//! Field-level differences are not errors; they are reported to the caller's sink.

use core::error::Error;
use core::fmt;

use twinrun_record::StreamError;

/// Which input a record or error comes from.
/// Legacy is the system being replaced; target is its replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    /// The legacy system's output.
    Legacy,
    /// The migrated system's output.
    Target,
}

/// Reason a comparison could not be configured or completed.
/// Every variant means no verdict, which a gate must treat as failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CompareError {
    /// No key slots were given.
    EmptyKey,
    /// A key slot is out of range, repeated, conditional or unparsed.
    InvalidKeySlot {
        /// Index of the slot in the plan.
        slot: usize,
    },
    /// A slot index given for a rule is out of range or unsuitable for it.
    InvalidSlot {
        /// Index of the slot in the plan.
        slot: usize,
    },
    /// A tolerance is below zero.
    NegativeTolerance,
    /// A record was not decoded with the comparison's plan.
    PlanMismatch {
        /// The input the record came from.
        side: Side,
    },
    /// An input could not be read or decoded.
    Stream {
        /// The input that failed.
        side: Side,
        /// The underlying failure.
        error: StreamError,
    },
    /// An input is not in ascending key order, so a merge join would pair records wrongly.
    Unsorted {
        /// The input that is out of order.
        side: Side,
        /// One-based position of the first out-of-order record.
        record: u64,
    },
    /// A control-total sum exceeded the decimal range.
    SumOverflow {
        /// Index of the slot whose sum overflowed.
        slot: usize,
    },
}

impl fmt::Display for CompareError {
    /// Writes a single-line description with positions only, never values.
    /// The wording is stable so that it can appear in evidence output.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKey => formatter.write_str("no key fields were given"),
            Self::InvalidKeySlot { slot } => write!(formatter, "slot {slot} cannot be a key"),
            Self::InvalidSlot { slot } => write!(formatter, "slot {slot} cannot take this rule"),
            Self::NegativeTolerance => formatter.write_str("tolerance is below zero"),
            Self::PlanMismatch { side } => {
                write!(formatter, "{side:?} record does not match the plan")
            }
            Self::Stream { side, error } => write!(formatter, "{side:?} input: {error}"),
            Self::Unsorted { side, record } => {
                write!(
                    formatter,
                    "{side:?} input is out of key order at record {record}"
                )
            }
            Self::SumOverflow { slot } => {
                write!(formatter, "control sum of slot {slot} overflowed")
            }
        }
    }
}

impl Error for CompareError {}
