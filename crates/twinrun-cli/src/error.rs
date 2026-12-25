//! Errors of the command-line tool and the exit code each one maps to.
//! Messages name options, files and positions, never record values.

use core::fmt;

/// Exit code for a run with no differences.
/// Limitations alone still exit with this code unless the caller asks otherwise.
pub const EXIT_PASSED: u8 = 0;

/// Exit code for a run that found differences.
/// CI must treat it as a failed check.
pub const EXIT_DIFFERENCES: u8 = 1;

/// Exit code for a run with no differences but with limitations, under `--fail-on-limitations`.
/// Lets a gate refuse results that are not fully verified.
pub const EXIT_LIMITATIONS: u8 = 2;

/// Exit code for invalid input: bad arguments, an unreadable copybook, a bad record file.
/// No verdict was reached.
pub const EXIT_INVALID_INPUT: u8 = 3;

/// Exit code for an environment problem such as a file that cannot be opened.
/// No verdict was reached; the run may succeed when retried.
pub const EXIT_ENVIRONMENT: u8 = 4;

/// Exit code for a defect in Twinrun itself.
/// No verdict was reached; please report it.
pub const EXIT_INTERNAL: u8 = 5;

/// Why a command could not produce a verdict.
/// Every variant carries a message suitable for standard error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    /// The arguments are missing, unknown or malformed.
    Usage(String),
    /// An input file or copybook is invalid.
    Input(String),
    /// A file could not be read or written.
    Environment(String),
    /// A defect in Twinrun.
    Internal(String),
}

impl CliError {
    /// Returns the process exit code for this error.
    /// Usage and input errors share the invalid-input code.
    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Usage(_) | Self::Input(_) => EXIT_INVALID_INPUT,
            Self::Environment(_) => EXIT_ENVIRONMENT,
            Self::Internal(_) => EXIT_INTERNAL,
        }
    }
}

impl fmt::Display for CliError {
    /// Writes `error: message`, adding a hint to run `twinrun help` for usage errors.
    /// The message never contains record values.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => {
                write!(formatter, "error: {message}\nrun `twinrun help` for usage")
            }
            Self::Input(message) | Self::Environment(message) => {
                write!(formatter, "error: {message}")
            }
            Self::Internal(message) => write!(
                formatter,
                "internal error: {message}; please report this defect"
            ),
        }
    }
}

/// Builds an input error from any displayable cause, with context.
/// Keeps call sites short when mapping library errors.
pub(crate) fn input(context: &str, cause: impl fmt::Display) -> CliError {
    CliError::Input(format!("{context}: {cause}"))
}

/// Builds an environment error from any displayable cause, with context.
/// Used for files that cannot be opened, read or written.
pub(crate) fn environment(context: &str, cause: impl fmt::Display) -> CliError {
    CliError::Environment(format!("{context}: {cause}"))
}
