use crate::error::{ParseError, Result};
use crate::record::{TransactionRecord, TransactionStatus, TransactionType};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};

pub struct TextParser;

impl TextParser {
    pub fn parse<R: Read>(reader: &mut R) -> Result<Vec<TransactionRecord>> {
        let buf_reader = BufReader::new(reader);
        let mut records = Vec::new();
        let mut current_fields: HashMap<String, String> = HashMap::new();
        let mut record_number = 1;

        for line_result in buf_reader.lines() {
            // line - это метод, который возвращает итератор для построчного чтения данных из буферизованного читателя
            let line = line_result?;
            let trimmed = line.trim(); // удаляет пробелы

            if trimmed.starts_with('#') {
                // если это комментарий то пропустить
                continue;
            }

            if trimmed.is_empty() {
                // если мы считали пустую строку
                if !current_fields.is_empty() {
                    // чтобы не создавать пустых записей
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

        if !current_fields.is_empty() {
            let record = Self::build_record(&current_fields, record_number)?;
            records.push(record);
        }

        Ok(records)
    }

    fn parse_key_value(line: &str) -> Option<(String, String)> {
        let parts: Vec<&str> = line.splitn(2, ':').collect();
        if parts.len() == 2 {
            let key = parts[0].trim().to_uppercase();
            let mut value = parts[1].trim().to_string();

            if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
                value = value[1..value.len() - 1].to_string();
            }

            Some((key, value))
        } else {
            None
        }
    }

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

pub struct TextSerializer;

impl TextSerializer {
    pub fn write<W: Write>(records: &[TransactionRecord], writer: &mut W) -> Result<()> {
        for (i, record) in records.iter().enumerate() {
            if i > 0 {
                writeln!(writer)?;
            }
            Self::write_record(record, writer)?;
        }
        Ok(())
    }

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
