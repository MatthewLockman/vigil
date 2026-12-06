//! The error type returned throughout vigil.

use std::error::Error;
use std::fmt;
use std::io;
use std::process::ExitStatus;

/// `Result` with [`VigilError`] as the error type, so signatures can say
/// `Result<Vec<Connection>>` instead of repeating the error type everywhere.
pub type Result<T> = std::result::Result<T, VigilError>;

/// Everything that can go wrong while collecting and reporting connections.
#[derive(Debug)]
pub enum VigilError {
    /// An I/O operation failed, such as starting a command.
    Io(io::Error),
    /// A command ran but exited with a failure status.
    Command {
        program: &'static str,
        status: ExitStatus,
        /// What the command printed to stderr, trimmed.
        stderr: String,
    },
    /// A line of command output looked like an entry but couldn't be parsed.
    Parse {
        program: &'static str,
        /// What was wrong with the line, e.g. `invalid PID`.
        reason: &'static str,
        /// The offending line, trimmed.
        line: String,
    },
    /// The command line was invalid, e.g. an unknown flag or a bad value.
    Usage(String),
}

impl VigilError {
    /// Builds a [`VigilError::Parse`], copying `line` so the error can outlive the output it came from.
    pub(crate) fn parse(program: &'static str, reason: &'static str, line: &str) -> Self {
        VigilError::Parse {
            program,
            reason,
            line: line.trim().to_string(),
        }
    }
}

impl fmt::Display for VigilError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VigilError::Io(err) => write!(f, "I/O error: {err}"),
            VigilError::Command {
                program,
                status,
                stderr,
            } => {
                write!(f, "`{program}` failed ({status})")?;
                if !stderr.is_empty() {
                    write!(f, ": {stderr}")?;
                }
                Ok(())
            }
            VigilError::Parse {
                program,
                reason,
                line,
            } => write!(f, "skipped {program} line ({reason}): {line}"),
            VigilError::Usage(message) => f.write_str(message),
        }
    }
}

impl Error for VigilError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            VigilError::Io(err) => Some(err),
            VigilError::Command { .. } | VigilError::Parse { .. } | VigilError::Usage(_) => None,
        }
    }
}

/// Lets `?` turn an `io::Error` into a `VigilError` automatically.
impl From<io::Error> for VigilError {
    fn from(err: io::Error) -> Self {
        VigilError::Io(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_error_shows_program_reason_and_line() {
        let err = VigilError::parse("netstat", "invalid PID", "  UDP 0.0.0.0:123 *:* abc \r");
        assert_eq!(
            err.to_string(),
            "skipped netstat line (invalid PID): UDP 0.0.0.0:123 *:* abc"
        );
    }

    #[test]
    fn io_error_converts_with_question_mark() {
        fn fails() -> Result<()> {
            Err(io::Error::new(io::ErrorKind::NotFound, "program not found"))?
        }

        let err = fails().unwrap_err();
        assert!(matches!(err, VigilError::Io(_)));
        assert_eq!(err.to_string(), "I/O error: program not found");
        assert!(err.source().is_some());
    }
}
