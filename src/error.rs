//! Error type shared by the parser and the command line front end.

use std::fmt;

/// Everything that can go wrong while reading or checking a mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModeError {
    /// The mode string had no digits at all.
    EmptyInput,
    /// A character was not an octal digit.
    InvalidDigit { ch: char, index: usize },
    /// The parsed value does not fit in twelve permission bits.
    OutOfRange { value: u32 },
    /// The effective mode differs from the one passed to `--check`.
    CheckMismatch { expected: u32, actual: u32 },
    /// A flag that takes a value was left without one.
    MissingValue { flag: &'static str },
    /// An unrecognised flag or a second positional argument.
    UnknownFlag { flag: String },
    /// No positional mode argument was supplied.
    MissingMode,
}

impl fmt::Display for ModeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModeError::EmptyInput => write!(f, "mode string is empty"),
            ModeError::InvalidDigit { ch, index } => {
                write!(f, "invalid digit {:?} at position {}", ch, index)
            }
            ModeError::OutOfRange { value } => {
                write!(f, "mode {:#o} exceeds the 0o7777 range", value)
            }
            ModeError::CheckMismatch { expected, actual } => {
                write!(f, "expected {:#o} but found {:#o}", expected, actual)
            }
            ModeError::MissingValue { flag } => write!(f, "{} needs a value", flag),
            ModeError::UnknownFlag { flag } => write!(f, "unrecognised argument {}", flag),
            ModeError::MissingMode => write!(f, "no mode argument given"),
        }
    }
}

impl std::error::Error for ModeError {}

#[cfg(test)]
mod tests {
    use super::ModeError;

    #[test]
    fn mismatch_message_uses_octal() {
        let error = ModeError::CheckMismatch {
            expected: 0o644,
            actual: 0o666,
        };
        assert_eq!(error.to_string(), "expected 0o644 but found 0o666");
    }

    #[test]
    fn missing_value_names_the_flag() {
        let error = ModeError::MissingValue { flag: "--umask" };
        assert_eq!(error.to_string(), "--umask needs a value");
    }

    #[test]
    fn invalid_digit_keeps_position() {
        let error = ModeError::InvalidDigit { ch: '9', index: 1 };
        assert_eq!(error.to_string(), "invalid digit '9' at position 1");
    }
}
