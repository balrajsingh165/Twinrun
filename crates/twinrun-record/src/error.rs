//! Error types for building a decoding plan, decoding a record and reading a file.
//! None of them carries record content, so all are safe to log.

use core::error::Error;
use core::fmt;
use std::io;

use twinrun_copybook::FieldId;

/// Reason a decoding plan could not be built from a layout.
/// Each variant is a fixed category so failures can be counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PlanErrorKind {
    /// A field identifier does not belong to the layout.
    UnknownField,
    /// The scope names a field that is not a top-level record.
    NotARecord,
    /// A fragment scope was requested but the layout's top-level items are records.
    AmbiguousRecord,
    /// A selected field does not redefine another field, or is outside the scope.
    InvalidSelection,
    /// Two selected fields redefine the same area.
    ConflictingSelection,
    /// The `DEPENDING ON` field is not found, or the name matches more than one field.
    DependingOnNotFound,
    /// The `DEPENDING ON` field is not an elementary numeric field.
    DependingOnNotNumeric,
    /// The `DEPENDING ON` field comes after the table it controls, or is not decoded.
    DependingOnAfterTable,
    /// The `DEPENDING ON` field is itself inside a table.
    DependingOnInTable,
    /// More than one `DEPENDING ON` table encloses the same field.
    NestedDependingOn,
    /// The layout expands to more slots than the accepted maximum.
    TooManySlots,
    /// An internal invariant failed. This indicates a defect in this crate.
    Internal,
}

impl PlanErrorKind {
    /// Returns the fixed, single-line description of the category.
    /// The wording is stable so that it can appear in evidence output.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::UnknownField => "field does not belong to the layout",
            Self::NotARecord => "scope is not a top-level record",
            Self::AmbiguousRecord => "layout holds records; name the record to decode",
            Self::InvalidSelection => "selected field does not redefine a field in scope",
            Self::ConflictingSelection => "two selected fields redefine the same area",
            Self::DependingOnNotFound => "depending-on field is missing or ambiguous",
            Self::DependingOnNotNumeric => "depending-on field is not elementary numeric",
            Self::DependingOnAfterTable => "depending-on field is not decoded before its table",
            Self::DependingOnInTable => "depending-on field is inside a table",
            Self::NestedDependingOn => "nested depending-on tables are not supported",
            Self::TooManySlots => "layout expands to too many fields",
            Self::Internal => "internal invariant failed; please report this defect",
        }
    }
}

/// A plan failure, with the field it concerns when there is one.
/// The field is an identifier, never a name or value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlanError {
    /// The field the failure concerns.
    pub field: Option<FieldId>,
    /// Category of the failure.
    pub kind: PlanErrorKind,
}

impl PlanError {
    /// Builds an error of `kind` about `field`.
    /// Exists so call sites stay on one line.
    #[must_use]
    pub const fn new(field: Option<FieldId>, kind: PlanErrorKind) -> Self {
        Self { field, kind }
    }
}

impl fmt::Display for PlanError {
    /// Writes the description, with the field index when there is one.
    /// No name or data is included.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.field {
            Some(field) => write!(
                formatter,
                "field {}: {}",
                field.index(),
                self.kind.description()
            ),
            None => formatter.write_str(self.kind.description()),
        }
    }
}

impl Error for PlanError {}

/// Reason a whole record could not be decoded.
/// Field-level problems are reported in cells instead, so one bad field never hides the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RecordError {
    /// The record is not the length the layout describes.
    LengthMismatch {
        /// Length the layout requires, in bytes.
        expected: usize,
        /// Length of the record given, in bytes.
        actual: usize,
    },
    /// An internal invariant failed. This indicates a defect in this crate.
    Internal,
}

impl fmt::Display for RecordError {
    /// Writes a single-line description.
    /// Only lengths are included.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, actual } => {
                write!(
                    formatter,
                    "record is {actual} bytes but the layout needs {expected}"
                )
            }
            Self::Internal => {
                formatter.write_str("internal invariant failed; please report this defect")
            }
        }
    }
}

impl Error for RecordError {}

/// Reason the next record could not be read from a file.
/// A short final record is reported, never padded or dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ReadError {
    /// The underlying reader failed.
    Io(io::ErrorKind),
    /// The input ended partway through a record.
    TruncatedRecord {
        /// Number of bytes of the incomplete record.
        length: usize,
    },
    /// The reader was interrupted more times in a row than the accepted maximum.
    TooManyInterrupts,
    /// The record length is zero, so no record can be read.
    ZeroLength,
}

impl fmt::Display for ReadError {
    /// Writes a single-line description.
    /// Only lengths and error kinds are included.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(kind) => write!(formatter, "read failed: {kind}"),
            Self::TruncatedRecord { length } => {
                write!(formatter, "input ends inside a record after {length} bytes")
            }
            Self::TooManyInterrupts => formatter.write_str("reader was interrupted too many times"),
            Self::ZeroLength => formatter.write_str("record length is zero"),
        }
    }
}

impl Error for ReadError {}
