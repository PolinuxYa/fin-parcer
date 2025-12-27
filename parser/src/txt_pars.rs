//! Модуль для работы с текстовым форматом транзакций.
//!
//! Текстовый формат использует структуру ключ-значение с поддержкой комментариев
//! и пустых строк для разделения записей.

use crate::error::{ParseError, Result};
use crate::record::{TransactionRecord, TransactionStatus, TransactionType};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};

/// Парсер для данных транзакций в текстовом формате.
pub struct TextParser;

impl TextParser {
    /// Парсит данные текстового формата из любого reader в записи транзакций.
    /// # Аргументы
    /// reader - Источник текстовых данных
    /// # Возвращает

    pub fn parse<R: Read>(reader: &mut R) -> Result<Vec<TransactionRecord>> {
        let buf_reader = BufReader::new(reader);
        let mut records = Vec::new();
        let mut current_fields: HashMap<String, String> = HashMap::new();
        let mut record_number = 1;

        for line_result in buf_reader.lines() {
            let line = line_result?;
            let trimmed = line.trim();

            if trimmed.starts_with('#') {
                // Пропускаем комментарии
                continue;
            }

            if trimmed.is_empty() {
                // Пустая строка означает конец текущей записи
                if !current_fields.is_empty() {
                    let record = Self::build_record(&current_fields, record_number)?;
                    records.push(record);
                    current_fields.clear();
                    record_number += 1;
                }
                continue;
            }

            if let Some((key, value)) = Self::parse_key_value(trimmed) {
                current_fields.insert(key, value);
            }
        }

        // Добавляем последнюю запись, если она есть
        if !current_fields.is_empty() {
            let record = Self::build_record(&current_fields, record_number)?;
            records.push(record);
        }

        Ok(records)
    }

    /// Парсит строку ключ-значение.
    fn parse_key_value(line: &str) -> Option<(String, String)> {
        let parts: Vec<&str> = line.splitn(2, ':').collect();
        if parts.len() == 2 {
            let key = parts[0].trim().to_uppercase();
            let mut value = parts[1].trim().to_string();

            // Удаляем кавычки, если они есть
            if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
                value = value[1..value.len() - 1].to_string();
            }

            Some((key, value))
        } else {
            None
        }
    }

    /// Создает запись транзакции из HashMap полей.
    fn build_record(
        fields: &HashMap<String, String>,
        record_num: usize,
    ) -> Result<TransactionRecord> {
        let get_field = |name: &str| -> Result<&String> {
            fields.get(name).ok_or_else(|| {
                ParseError::MissingField(format!("{} in record {}", name, record_num))
            })
        };

        let parse_u64 = |name: &str| -> Result<u64> {
            get_field(name)?
                .parse::<u64>()
                .map_err(|e| ParseError::InvalidFieldValue {
                    field: name.to_string(),
                    message: format!("record {}: {}", record_num, e),
                })
        };

        let parse_i64 = |name: &str| -> Result<i64> {
            get_field(name)?
                .parse::<i64>()
                .map_err(|e| ParseError::InvalidFieldValue {
                    field: name.to_string(),
                    message: format!("record {}: {}", record_num, e),
                })
        };

        let tx_id = parse_u64("TX_ID")?;
        let tx_type: TransactionType = get_field("TX_TYPE")?.parse()?;
        let from_user_id = parse_u64("FROM_USER_ID")?;
        let to_user_id = parse_u64("TO_USER_ID")?;
        let amount = parse_i64("AMOUNT")?;
        let timestamp = parse_u64("TIMESTAMP")?;
        let status: TransactionStatus = get_field("STATUS")?.parse()?;
        let description = get_field("DESCRIPTION")?.clone();

        Ok(TransactionRecord {
            tx_id,
            tx_type,
            from_user_id,
            to_user_id,
            amount,
            timestamp,
            status,
            description,
        })
    }
}

/// Сериализатор для записи записей транзакций в текстовом формате.
pub struct TextSerializer;

impl TextSerializer {
    /// Записывает записи транзакций в любой поток в текстовом формате.
    /// # Аргументы
    /// records - Список транзакций для записи
    /// writer - Назначение для записи
    /// # Возвращает
    /// `Ok(())` при успешной записи или ошибку.

    pub fn write<W: Write>(records: &[TransactionRecord], writer: &mut W) -> Result<()> {
        for (i, record) in records.iter().enumerate() {
            if i > 0 {
                writeln!(writer)?;
            }
            Self::write_record(record, writer)?;
        }
        Ok(())
    }

    /// Записывает одну запись в текстовом формате.
    fn write_record<W: Write>(record: &TransactionRecord, writer: &mut W) -> Result<()> {
        writeln!(writer, "TX_ID: {}", record.tx_id)?;
        writeln!(writer, "TX_TYPE: {}", record.tx_type)?;
        writeln!(writer, "FROM_USER_ID: {}", record.from_user_id)?;
        writeln!(writer, "TO_USER_ID: {}", record.to_user_id)?;
        writeln!(writer, "AMOUNT: {}", record.amount)?;
        writeln!(writer, "TIMESTAMP: {}", record.timestamp)?;
        writeln!(writer, "STATUS: {}", record.status)?;
        writeln!(writer, "DESCRIPTION: \"{}\"", record.description)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{TransactionStatus, TransactionType};
    use std::io::Cursor;

    #[test]
    fn test_text_parse_single_record() {
        let text_data = r#"TX_ID: 1
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
TO_USER_ID: 100
AMOUNT: 5000
TIMESTAMP: 1234567890
STATUS: SUCCESS
DESCRIPTION: "Test deposit"
"#;

        let mut reader = Cursor::new(text_data);
        let records = TextParser::parse(&mut reader).unwrap();

        assert_eq!(records.len(), 1);
        assert_eq!(records[0].tx_id, 1);
        assert_eq!(records[0].tx_type, TransactionType::Deposit);
        assert_eq!(records[0].amount, 5000);
        assert_eq!(records[0].description, "Test deposit");
    }

    #[test]
    fn test_text_parse_multiple_records() {
        let text_data = r#"TX_ID: 1
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
TO_USER_ID: 100
AMOUNT: 5000
TIMESTAMP: 1234567890
STATUS: SUCCESS
DESCRIPTION: "First"

TX_ID: 2
TX_TYPE: TRANSFER
FROM_USER_ID: 100
TO_USER_ID: 200
AMOUNT: -1000
TIMESTAMP: 1234567900
STATUS: PENDING
DESCRIPTION: "Second"
"#;

        let mut reader = Cursor::new(text_data);
        let records = TextParser::parse(&mut reader).unwrap();

        assert_eq!(records.len(), 2);
        assert_eq!(records[0].tx_id, 1);
        assert_eq!(records[0].tx_type, TransactionType::Deposit);
        assert_eq!(records[1].tx_id, 2);
        assert_eq!(records[1].tx_type, TransactionType::Transfer);
        assert_eq!(records[1].amount, -1000);
    }

    #[test]
    fn test_text_parse_with_comments() {
        let text_data = r#"# This is a comment
TX_ID: 1
# Another comment
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
TO_USER_ID: 100
AMOUNT: 5000
TIMESTAMP: 1234567890
STATUS: SUCCESS
DESCRIPTION: "Test with comments"
"#;

        let mut reader = Cursor::new(text_data);
        let records = TextParser::parse(&mut reader).unwrap();

        assert_eq!(records.len(), 1);
        assert_eq!(records[0].tx_id, 1);
        assert_eq!(records[0].description, "Test with comments");
    }

    #[test]
    fn test_text_parse_with_extra_spaces() {
        let text_data = r#"  TX_ID:  1
  TX_TYPE:  DEPOSIT
  FROM_USER_ID:  0
  TO_USER_ID:  100
  AMOUNT:  5000
  TIMESTAMP:  1234567890
  STATUS:  SUCCESS
  DESCRIPTION:  "Test with spaces"
"#;

        let mut reader = Cursor::new(text_data);
        let records = TextParser::parse(&mut reader).unwrap();

        assert_eq!(records.len(), 1);
        assert_eq!(records[0].tx_id, 1);
        assert_eq!(records[0].description, "Test with spaces");
    }

    #[test]
    fn test_text_parse_without_quotes() {
        let text_data = r#"TX_ID: 1
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
TO_USER_ID: 100
AMOUNT: 5000
TIMESTAMP: 1234567890
STATUS: SUCCESS
DESCRIPTION: Test without quotes
"#;

        let mut reader = Cursor::new(text_data);
        let records = TextParser::parse(&mut reader).unwrap();

        assert_eq!(records.len(), 1);
        assert_eq!(records[0].description, "Test without quotes");
    }

    #[test]
    fn test_text_parse_missing_field() {
        let text_data = r#"TX_ID: 1
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
# Missing TO_USER_ID
AMOUNT: 5000
TIMESTAMP: 1234567890
STATUS: SUCCESS
DESCRIPTION: "Test"
"#;

        let mut reader = Cursor::new(text_data);
        let result = TextParser::parse(&mut reader);

        assert!(matches!(result, Err(ParseError::MissingField(_))));
    }

    #[test]
    fn test_text_parse_invalid_number() {
        let text_data = r#"TX_ID: abc
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
TO_USER_ID: 100
AMOUNT: 5000
TIMESTAMP: 1234567890
STATUS: SUCCESS
DESCRIPTION: "Test"
"#;

        let mut reader = Cursor::new(text_data);
        let result = TextParser::parse(&mut reader);

        assert!(matches!(result, Err(ParseError::InvalidFieldValue { .. })));
    }

    #[test]
    fn test_text_parse_empty_input() {
        let text_data = "";
        let mut reader = Cursor::new(text_data);
        let records = TextParser::parse(&mut reader).unwrap();

        assert_eq!(records.len(), 0);
    }

    #[test]
    fn test_text_parse_only_comments() {
        let text_data = r#"# Comment 1
# Comment 2
# Comment 3
"#;

        let mut reader = Cursor::new(text_data);
        let records = TextParser::parse(&mut reader).unwrap();

        assert_eq!(records.len(), 0);
    }

    #[test]
    fn test_text_parse_only_empty_lines() {
        let text_data = "\n\n\n\n";
        let mut reader = Cursor::new(text_data);
        let records = TextParser::parse(&mut reader).unwrap();

        assert_eq!(records.len(), 0);
    }

    #[test]
    fn test_text_serialize_single_record() {
        let record = TransactionRecord {
            tx_id: 1,
            tx_type: TransactionType::Deposit,
            from_user_id: 0,
            to_user_id: 100,
            amount: 5000,
            timestamp: 1234567890,
            status: TransactionStatus::Success,
            description: "Test deposit".to_string(),
        };

        let mut writer = Cursor::new(Vec::new());
        TextSerializer::write(&[record], &mut writer).unwrap();

        let output = String::from_utf8(writer.into_inner()).unwrap();
        let expected = r#"TX_ID: 1
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
TO_USER_ID: 100
AMOUNT: 5000
TIMESTAMP: 1234567890
STATUS: SUCCESS
DESCRIPTION: "Test deposit"
"#;

        assert_eq!(output, expected);
    }

    #[test]
    fn test_text_serialize_multiple_records() {
        let records = vec![
            TransactionRecord {
                tx_id: 1,
                tx_type: TransactionType::Deposit,
                from_user_id: 0,
                to_user_id: 100,
                amount: 5000,
                timestamp: 1234567890,
                status: TransactionStatus::Success,
                description: "First".to_string(),
            },
            TransactionRecord {
                tx_id: 2,
                tx_type: TransactionType::Transfer,
                from_user_id: 100,
                to_user_id: 200,
                amount: -1000,
                timestamp: 1234567900,
                status: TransactionStatus::Pending,
                description: "Second".to_string(),
            },
        ];

        let mut writer = Cursor::new(Vec::new());
        TextSerializer::write(&records, &mut writer).unwrap();

        let output = String::from_utf8(writer.into_inner()).unwrap();
        assert!(output.contains("TX_ID: 1"));
        assert!(output.contains("TX_ID: 2"));
        assert!(output.contains("\n\n")); // Должен быть пустая строка между записями
    }

    #[test]
    fn test_text_serialize_empty_description() {
        let record = TransactionRecord {
            tx_id: 1,
            tx_type: TransactionType::Deposit,
            from_user_id: 0,
            to_user_id: 100,
            amount: 5000,
            timestamp: 1234567890,
            status: TransactionStatus::Success,
            description: String::new(),
        };

        let mut writer = Cursor::new(Vec::new());
        TextSerializer::write(&[record], &mut writer).unwrap();

        let output = String::from_utf8(writer.into_inner()).unwrap();
        assert!(output.contains("DESCRIPTION: \"\""));
    }

    #[test]
    fn test_text_serialize_special_characters() {
        let record = TransactionRecord {
            tx_id: 1,
            tx_type: TransactionType::Deposit,
            from_user_id: 0,
            to_user_id: 100,
            amount: 5000,
            timestamp: 1234567890,
            status: TransactionStatus::Success,
            description: "Test \"quoted\" description".to_string(),
        };

        let mut writer = Cursor::new(Vec::new());
        TextSerializer::write(&[record], &mut writer).unwrap();

        let output = String::from_utf8(writer.into_inner()).unwrap();
        assert!(output.contains("DESCRIPTION: \"Test \"quoted\" description\""));
    }

    #[test]
    fn test_text_roundtrip() {
        let original_records = vec![
            TransactionRecord {
                tx_id: 1,
                tx_type: TransactionType::Deposit,
                from_user_id: 0,
                to_user_id: 100,
                amount: 5000,
                timestamp: 1234567890,
                status: TransactionStatus::Success,
                description: "First deposit".to_string(),
            },
            TransactionRecord {
                tx_id: 2,
                tx_type: TransactionType::Transfer,
                from_user_id: 100,
                to_user_id: 200,
                amount: -1000,
                timestamp: 1234567900,
                status: TransactionStatus::Pending,
                description: "Transfer with \"quotes\"".to_string(),
            },
        ];

        // Сериализуем
        let mut writer = Cursor::new(Vec::new());
        TextSerializer::write(&original_records, &mut writer).unwrap();

        // Десериализуем
        let mut reader = Cursor::new(writer.into_inner());
        let parsed_records = TextParser::parse(&mut reader).unwrap();

        assert_eq!(original_records.len(), parsed_records.len());
        assert_eq!(original_records[0].tx_id, parsed_records[0].tx_id);
        assert_eq!(
            original_records[0].description,
            parsed_records[0].description
        );
        assert_eq!(
            original_records[1].description,
            parsed_records[1].description
        );
    }

    #[test]
    fn test_text_parse_key_value() {
        assert_eq!(
            TextParser::parse_key_value("TX_ID: 123"),
            Some(("TX_ID".to_string(), "123".to_string()))
        );

        assert_eq!(
            TextParser::parse_key_value("DESCRIPTION: \"test\""),
            Some(("DESCRIPTION".to_string(), "test".to_string()))
        );

        assert_eq!(
            TextParser::parse_key_value("DESCRIPTION: test"),
            Some(("DESCRIPTION".to_string(), "test".to_string()))
        );

        assert_eq!(
            TextParser::parse_key_value("  KEY  :  VALUE  "),
            Some(("KEY".to_string(), "VALUE".to_string()))
        );

        // Невалидные случаи
        assert_eq!(TextParser::parse_key_value(""), None);
        assert_eq!(TextParser::parse_key_value("KEY"), None);
        assert_eq!(TextParser::parse_key_value(":"), None);
    }
}
