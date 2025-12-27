//! Библиотека для парсинга, сериализации и десериализации финансовых транзакций.
//!
//! # Поддерживаемые форматы
//! CSV - значения, разделенные запятыми, с заголовком
//! Text - человекочитаемый формат ключ-значение
//! Binary - компактный бинарный формат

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

/// Поддерживаемые форматы файлов транзакций.
/// # Варианты
/// Csv - Формат CSV с заголовком
/// Text - Текстовый формат ключ-значение
/// Binary - Бинарный формат с фиксированной структурой
///
/// # Пример ( чтобы не забыть )

/// use parser::Format;
/// use std::str::FromStr;

/// let format = Format::from_str("csv").unwrap();
/// assert_eq!(format, Format::Csv);
/// ```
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

/// Парсит транзакции из потока в указанном формате.
/// # Аргументы
/// reader - Источник данных, реализующий `Read`
/// format - Формат входных данных
/// # Возвращает
/// Вектор `TransactionRecord` или ошибку парсинга.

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

/// Записывает транзакции в поток в указанном формате.
/// # Аргументы
/// records - Список транзакций для записи
/// writer - Назначение для записи, реализующее `Write`
/// format - Формат выходных данных
/// # Возвращает
/// `Ok(())` при успешной записи или ошибку.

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{TransactionStatus, TransactionType};
    use std::io::Cursor;

    #[test]
    fn test_format_from_str() {
        assert_eq!(Format::from_str("csv").unwrap(), Format::Csv);
        assert_eq!(Format::from_str("CSV").unwrap(), Format::Csv);
        assert_eq!(Format::from_str("text").unwrap(), Format::Text);
        assert_eq!(Format::from_str("TEXT").unwrap(), Format::Text);
        assert_eq!(Format::from_str("txt").unwrap(), Format::Text);
        assert_eq!(Format::from_str("binary").unwrap(), Format::Binary);
        assert_eq!(Format::from_str("BINARY").unwrap(), Format::Binary);
        assert_eq!(Format::from_str("bin").unwrap(), Format::Binary);

        assert!(Format::from_str("invalid").is_err());
        assert!(Format::from_str("json").is_err());
    }

    #[test]
    fn test_format_display() {
        assert_eq!(Format::Csv.to_string(), "csv");
        assert_eq!(Format::Text.to_string(), "text");
        assert_eq!(Format::Binary.to_string(), "binary");
    }

    #[test]
    fn test_parse_from_reader_csv() {
        let csv_data = "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION\n1,DEPOSIT,0,100,5000,1234567890,SUCCESS,Test deposit";
        let mut reader = Cursor::new(csv_data);
        let records = parse_from_reader(&mut reader, Format::Csv).unwrap();

        assert_eq!(records.len(), 1);
        assert_eq!(records[0].tx_id, 1);
        assert_eq!(records[0].tx_type, TransactionType::Deposit);
        assert_eq!(records[0].description, "Test deposit");
    }

    #[test]
    fn test_parse_from_reader_text() {
        let text_data = "TX_ID: 1\nTX_TYPE: DEPOSIT\nFROM_USER_ID: 0\nTO_USER_ID: 100\nAMOUNT: 5000\nTIMESTAMP: 1234567890\nSTATUS: SUCCESS\nDESCRIPTION: \"Test deposit\"\n";
        let mut reader = Cursor::new(text_data);
        let records = parse_from_reader(&mut reader, Format::Text).unwrap();

        assert_eq!(records.len(), 1);
        assert_eq!(records[0].tx_id, 1);
        assert_eq!(records[0].tx_type, TransactionType::Deposit);
        assert_eq!(records[0].description, "Test deposit");
    }

    #[test]
    fn test_write_to_writer_csv() {
        let records = vec![TransactionRecord::new(
            1,
            TransactionType::Deposit,
            0,
            100,
            5000,
            1234567890,
            TransactionStatus::Success,
            "Test".to_string(),
        )];

        let mut writer = Cursor::new(Vec::new());
        write_to_writer(&records, &mut writer, Format::Csv).unwrap();

        let output = String::from_utf8(writer.into_inner()).unwrap();
        assert!(output.contains("TX_ID,TX_TYPE"));
        assert!(output.contains("1,DEPOSIT"));
    }

    #[test]
    fn test_write_to_writer_text() {
        let records = vec![TransactionRecord::new(
            2,
            TransactionType::Transfer,
            100,
            200,
            -1000,
            1234567900,
            TransactionStatus::Pending,
            "Transfer".to_string(),
        )];

        let mut writer = Cursor::new(Vec::new());
        write_to_writer(&records, &mut writer, Format::Text).unwrap();

        let output = String::from_utf8(writer.into_inner()).unwrap();
        assert!(output.contains("TX_ID: 2"));
        assert!(output.contains("TX_TYPE: TRANSFER"));
    }

    #[test]
    fn test_full_roundtrip() {
        let records = vec![
            TransactionRecord::new(
                1,
                TransactionType::Deposit,
                0,
                100,
                5000,
                1234567890,
                TransactionStatus::Success,
                "Deposit 1".to_string(),
            ),
            TransactionRecord::new(
                2,
                TransactionType::Transfer,
                100,
                200,
                -1000,
                1234567900,
                TransactionStatus::Pending,
                "Transfer".to_string(),
            ),
        ];

        // CSV roundtrip
        let mut csv_writer = Cursor::new(Vec::new());
        write_to_writer(&records, &mut csv_writer, Format::Csv).unwrap();
        let mut csv_reader = Cursor::new(csv_writer.into_inner());
        let csv_parsed = parse_from_reader(&mut csv_reader, Format::Csv).unwrap();
        assert_eq!(records.len(), csv_parsed.len());
        assert_eq!(records[0].description, csv_parsed[0].description);

        // Text roundtrip
        let mut text_writer = Cursor::new(Vec::new());
        write_to_writer(&records, &mut text_writer, Format::Text).unwrap();
        let mut text_reader = Cursor::new(text_writer.into_inner());
        let text_parsed = parse_from_reader(&mut text_reader, Format::Text).unwrap();
        assert_eq!(records.len(), text_parsed.len());
        assert_eq!(records[1].amount, text_parsed[1].amount);
    }
}
