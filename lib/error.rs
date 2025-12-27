// src/error.rs
use std::fmt;

/// Error type for parsing operations.
#[derive(Debug)]
pub enum ParseError {
    /// The input format is invalid
    InvalidFormat(String),

    /// CSV header doesn't match expected format
    InvalidCsvHeader { expected: String, actual: String },

    /// Field has an invalid value
    InvalidFieldValue { field: String, message: String },

    /// Required field is missing
    MissingField(String),

    /// Invalid transaction type
    InvalidTransactionType(String),

    /// Invalid transaction status
    InvalidStatus(String),

    /// Invalid magic bytes in binary format
    InvalidMagic([u8; 4]),

    /// I/O error occurred
    Io(std::io::Error),
}

pub type Result<T> = std::result::Result<T, ParseError>;

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::InvalidFormat(msg) => write!(f, "Invalid format: {}", msg),
            ParseError::InvalidCsvHeader { expected, actual } => {
                write!(
                    f,
                    "Invalid CSV header. Expected: '{}', Got: '{}'",
                    expected, actual
                )
            }
            ParseError::InvalidFieldValue { field, message } => {
                write!(f, "Invalid field '{}': {}", field, message)
            }
            ParseError::MissingField(field) => write!(f, "Missing required field: {}", field),
            ParseError::InvalidTransactionType(t) => {
                write!(f, "Invalid transaction type: {}", t)
            }
            ParseError::InvalidStatus(s) => write!(f, "Invalid transaction status: {}", s),
            ParseError::InvalidMagic(bytes) => {
                write!(f, "Invalid magic bytes: {:02X?}", bytes)
            }
            ParseError::Io(e) => write!(f, "I/O error: {}", e),
        }
    }
}

impl std::error::Error for ParseError {}

impl From<std::io::Error> for ParseError {
    fn from(err: std::io::Error) -> Self {
        ParseError::Io(err)
    }
}

impl From<std::num::ParseIntError> for ParseError {
    fn from(err: std::num::ParseIntError) -> Self {
        ParseError::InvalidFormat(format!("Parse integer error: {}", err))
    }
}

impl From<std::string::FromUtf8Error> for ParseError {
    fn from(err: std::string::FromUtf8Error) -> Self {
        ParseError::InvalidFormat(format!("UTF-8 conversion error: {}", err))
    }
}
