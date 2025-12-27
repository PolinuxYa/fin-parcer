pub mod bin_pars;
pub mod csv_pars;
pub mod error;
pub mod record;
pub mod txt_pars;

pub use bin_pars::{BinParser, BinSerializer};
pub use csv_pars::{CsvParser, CsvSerializer};
pub use error::{ParseError, Result};
pub use record::{TransactionRecord, TransactionStatus, TransactionType};
pub use txt_pars::{TextParser, TextSerializer};

use std::io::{Read, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Comma-separated values format with header row
    Csv,
    /// Human-readable key-value text format
    Text,
    /// Compact binary format
    Binary,
}

impl std::str::FromStr for Format {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "csv" => Ok(Self::Csv),
            "text" | "txt" => Ok(Self::Text),
            "binary" | "bin" => Ok(Self::Binary),
            _ => Err(ParseError::InvalidFormat(format!(
                "Unknown format '{}'. Supported formats: csv, text, binary",
                s
            ))),
        }
    }
}

impl std::fmt::Display for Format {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Csv => write!(f, "csv"),
            Self::Text => write!(f, "text"),
            Self::Binary => write!(f, "binary"),
        }
    }
}

pub fn parse_from_reader<R: Read>(
    reader: &mut R,
    format: Format,
) -> Result<Vec<TransactionRecord>> {
    match format {
        Format::Csv => CsvParser::parse(reader),
        Format::Text => TextParser::parse(reader),
        Format::Binary => BinParser::parse(reader),
    }
}

pub fn write_to_writer<W: Write>(
    records: &[TransactionRecord],
    writer: &mut W,
    format: Format,
) -> Result<()> {
    match format {
        Format::Csv => CsvSerializer::write(records, writer),
        Format::Text => TextSerializer::write(records, writer),
        Format::Binary => BinSerializer::write(records, writer),
    }
}
