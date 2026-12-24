//! Error type for copybook parsing and layout resolution.
//! Errors carry a line number and a fixed description, never copybook text.

use core::error::Error;
use core::fmt;

/// Reason a copybook could not be turned into a layout.
/// Each variant is a fixed category so errors can be counted and grouped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParseErrorKind {
    /// The source exceeds the accepted size.
    SourceTooLarge,
    /// The source declares more entries than the accepted maximum.
    TooManyEntries,
    /// A fixed-format line has an indicator other than space, `*`, `/`, `D` or `-`.
    InvalidIndicator,
    /// A continuation line was found. Continued literals are not supported yet.
    ContinuationUnsupported,
    /// A quoted literal is not closed on its line.
    UnterminatedLiteral,
    /// An entry does not start with a level number from 1 to 49, 66, 77 or 88.
    InvalidLevel,
    /// A level number does not match any enclosing or sibling level.
    InconsistentLevel,
    /// A token appears where no clause can start.
    UnexpectedToken,
    /// A clause is missing a required operand.
    MissingOperand,
    /// The same clause appears twice in one entry.
    DuplicateClause,
    /// The source ends inside an entry that has no terminating period.
    MissingPeriod,
    /// A picture string is malformed.
    InvalidPicture,
    /// A picture string uses a symbol that is valid COBOL but not supported.
    UnsupportedPicture,
    /// A numeric picture declares no digits or more than the supported maximum.
    DigitsOutOfRange,
    /// A clause or usage is valid COBOL but would change offsets in an unsupported way.
    UnsupportedClause,
    /// An elementary item has no picture and its usage needs one.
    MissingPicture,
    /// The usage does not suit the picture, or a group declares a picture.
    UsageConflict,
    /// An `OCCURS` clause has invalid bounds or appears at level 01 or 77.
    InvalidOccurs,
    /// A `REDEFINES` clause does not name the preceding sibling area.
    InvalidRedefines,
    /// The computed record length exceeds the accepted maximum.
    RecordTooLarge,
    /// An internal invariant failed. This indicates a defect in the parser.
    Internal,
}

impl ParseErrorKind {
    /// Returns the fixed, single-line description of the error category.
    /// The wording is stable so that it can appear in evidence output.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::SourceTooLarge => "copybook exceeds the accepted size",
            Self::TooManyEntries => "copybook declares too many entries",
            Self::InvalidIndicator => "indicator column holds an unknown character",
            Self::ContinuationUnsupported => "continuation lines are not supported",
            Self::UnterminatedLiteral => "literal is not closed on its line",
            Self::InvalidLevel => "entry does not start with a valid level number",
            Self::InconsistentLevel => "level number does not match an enclosing level",
            Self::UnexpectedToken => "token cannot start a clause here",
            Self::MissingOperand => "clause is missing an operand",
            Self::DuplicateClause => "clause appears twice in one entry",
            Self::MissingPeriod => "entry is not terminated by a period",
            Self::InvalidPicture => "picture string is malformed",
            Self::UnsupportedPicture => "picture symbol is not supported",
            Self::DigitsOutOfRange => "numeric picture has no digits or too many",
            Self::UnsupportedClause => "clause or usage is not supported",
            Self::MissingPicture => "elementary item has no picture",
            Self::UsageConflict => "usage does not suit the picture",
            Self::InvalidOccurs => "occurs clause is invalid",
            Self::InvalidRedefines => "redefines does not name the preceding sibling",
            Self::RecordTooLarge => "record length exceeds the accepted maximum",
            Self::Internal => "internal invariant failed; please report this defect",
        }
    }
}

/// A parse failure located at a one-based source line.
/// Line zero means the error concerns the whole source rather than one line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ParseError {
    /// One-based line of the offending entry or token.
    pub line: u32,
    /// Category of the failure.
    pub kind: ParseErrorKind,
}

impl ParseError {
    /// Builds an error of `kind` at `line`.
    /// Exists so call sites stay on one line.
    #[must_use]
    pub const fn new(line: u32, kind: ParseErrorKind) -> Self {
        Self { line, kind }
    }
}

impl fmt::Display for ParseError {
    /// Writes `line N: description` on a single line.
    /// No copybook text is included, so the output is safe to log.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.kind.description())
    }
}

impl Error for ParseError {}
