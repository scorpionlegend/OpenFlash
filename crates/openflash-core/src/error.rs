//! Error types shared across the OpenFlash runtime.

use std::fmt;

/// Result alias used throughout OpenFlash.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors produced by OpenFlash components.
#[derive(Debug)]
pub enum Error {
    /// A feature is recognized but has not been implemented yet.
    NotYetImplemented(&'static str),
    /// The input is well-formed but uses something OpenFlash does not support.
    Unsupported(String),
    /// The input is malformed or failed validation.
    InvalidData(String),
    /// An underlying I/O operation failed.
    Io(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotYetImplemented(feature) => {
                write!(f, "{feature} is not implemented yet")
            }
            Self::Unsupported(what) => write!(f, "unsupported: {what}"),
            Self::InvalidData(what) => write!(f, "invalid data: {what}"),
            Self::Io(err) => write!(f, "I/O error: {err}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}
