use crate::error::{ParseError, Result};
use crate::record::TransactionRecord;
use std::io::{BufRead, BufReader, Read, Write};

const CSV_HEADER: &str =
    "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION";

pub struct CsvParser;

impl CsvParser {
    /// Parse CSV format data from any reader into transaction records.
    pub fn parse<R: Read>(reader: &mut R) -> Result<Vec<TransactionRecord>> {
        let buf_reader = BufReader::new(reader);
        let mut lines = buf_reader.lines();
        let mut records = Vec::new();

        // Read and validate header
        let header = lines
            .next()
            .ok_or_else(|| ParseError::InvalidFormat("Empty CSV file".to_string()))??;

        if header.trim() != CSV_HEADER {
            return Err(ParseError::InvalidCsvHeader {
                expected: CSV_HEADER.to_string(),
                actual: header,
            });
        }

        // Parse each record
        for (line_num, line_result) in lines.enumerate() {
            let line = line_result?;
            let trimmed = line.trim();

            if trimmed.is_empty() {
                continue;
            }

            let record = Self::parse_line(trimmed, line_num + 2)?;
            records.push(record);
        }

        Ok(records)
    }

    /// Parse a single CSV line with proper CSV quoting handling
    fn parse_line(line: &str, line_num: usize) -> Result<TransactionRecord> {
        let fields = Self::parse_csv_fields(line, line_num)?;

        if fields.len() != 8 {
            return Err(ParseError::InvalidFormat(format!(
                "Line {}: expected 8 fields, got {}",
                line_num,
                fields.len()
            )));
        }

        // Parse each field using specific parsing methods
        let tx_id = Self::parse_u64_field(&fields[0], "TX_ID", line_num)?;
        let tx_type = Self::parse_transaction_type(&fields[1], line_num)?;
        let from_user_id = Self::parse_u64_field(&fields[2], "FROM_USER_ID", line_num)?;
        let to_user_id = Self::parse_u64_field(&fields[3], "TO_USER_ID", line_num)?;
        let amount = Self::parse_i64_field(&fields[4], "AMOUNT", line_num)?;
        let timestamp = Self::parse_u64_field(&fields[5], "TIMESTAMP", line_num)?;
        let status = Self::parse_status(&fields[6], line_num)?;
        let description = fields[7].trim().to_string();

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

    /// Parse CSV fields with proper quoting and escaping
    fn parse_csv_fields(line: &str, line_num: usize) -> Result<Vec<String>> {
        let mut fields = Vec::new();
        let mut current_field = String::new();
        let mut chars = line.chars().peekable();
        let mut in_quotes = false;

        while let Some(ch) = chars.next() {
            match ch {
                '"' => {
                    if in_quotes {
                        // Check if this is an escaped quote ("")
                        if chars.peek() == Some(&'"') {
                            chars.next(); // Skip the second quote
                            current_field.push('"');
                        } else {
                            in_quotes = false;
                        }
                    } else {
                        in_quotes = true;
                    }
                }
                ',' if !in_quotes => {
                    fields.push(current_field);
                    current_field = String::new();
                }
                _ => {
                    current_field.push(ch);
                }
            }
        }

        // Add the last field
        fields.push(current_field);

        // Check for unclosed quotes
        if in_quotes {
            return Err(ParseError::InvalidFormat(format!(
                "Line {}: unclosed quote",
                line_num
            )));
        }

        Ok(fields)
    }

    // Helper methods for parsing specific field types

    /// Parse a u64 field with proper error handling
    fn parse_u64_field(field: &str, name: &str, line_num: usize) -> Result<u64> {
        let trimmed = field.trim();
        if trimmed.is_empty() {
            return Err(ParseError::InvalidFieldValue {
                field: name.to_string(),
                message: format!("line {}: field cannot be empty", line_num),
            });
        }

        trimmed
            .parse::<u64>()
            .map_err(|e| ParseError::InvalidFieldValue {
                field: name.to_string(),
                message: format!("line {}: {}", line_num, e),
            })
    }

    /// Parse an i64 field with proper error handling
    fn parse_i64_field(field: &str, name: &str, line_num: usize) -> Result<i64> {
        let trimmed = field.trim();
        if trimmed.is_empty() {
            return Err(ParseError::InvalidFieldValue {
                field: name.to_string(),
                message: format!("line {}: field cannot be empty", line_num),
            });
        }

        trimmed
            .parse::<i64>()
            .map_err(|e| ParseError::InvalidFieldValue {
                field: name.to_string(),
                message: format!("line {}: {}", line_num, e),
            })
    }

    /// Parse TransactionType enum field
    fn parse_transaction_type(
        field: &str,
        line_num: usize,
    ) -> Result<crate::record::TransactionType> {
        let trimmed = field.trim();
        if trimmed.is_empty() {
            return Err(ParseError::InvalidFieldValue {
                field: "TX_TYPE".to_string(),
                message: format!("line {}: field cannot be empty", line_num),
            });
        }

        trimmed.parse().map_err(|e| ParseError::InvalidFieldValue {
            field: "TX_TYPE".to_string(),
            message: format!("line {}: {}", line_num, e),
        })
    }

    /// Parse TransactionStatus enum field
    fn parse_status(field: &str, line_num: usize) -> Result<crate::record::TransactionStatus> {
        let trimmed = field.trim();
        if trimmed.is_empty() {
            return Err(ParseError::InvalidFieldValue {
                field: "STATUS".to_string(),
                message: format!("line {}: field cannot be empty", line_num),
            });
        }

        trimmed.parse().map_err(|e| ParseError::InvalidFieldValue {
            field: "STATUS".to_string(),
            message: format!("line {}: {}", line_num, e),
        })
    }
}

/// Serializer for writing transaction records to CSV format.
pub struct CsvSerializer;

impl CsvSerializer {
    /// Write transaction records to any writer in CSV format.
    pub fn write<W: Write>(records: &[TransactionRecord], writer: &mut W) -> Result<()> {
        writeln!(writer, "{}", CSV_HEADER)?;

        for record in records {
            Self::write_record(record, writer)?;
        }

        Ok(())
    }

    fn write_record<W: Write>(record: &TransactionRecord, writer: &mut W) -> Result<()> {
        // Escape the description field for CSV
        let escaped_description = Self::escape_csv_field(&record.description);

        writeln!(
            writer,
            "{},{},{},{},{},{},{},{}",
            record.tx_id,
            record.tx_type,
            record.from_user_id,
            record.to_user_id,
            record.amount,
            record.timestamp,
            record.status,
            escaped_description
        )?;

        Ok(())
    }

    /// Escape a field for CSV format
    fn escape_csv_field(field: &str) -> String {
        // If field contains commas, quotes, or newlines, it needs quoting
        let needs_quoting = field.contains(',')
            || field.contains('"')
            || field.contains('\n')
            || field.contains('\r');

        if needs_quoting {
            // Escape quotes by doubling them
            let escaped = field.replace('"', "\"\"");
            format!("\"{}\"", escaped)
        } else {
            field.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{TransactionStatus, TransactionType};
    use std::io::Cursor;

    #[test]
    fn test_csv_roundtrip() {
        let records = vec![
            TransactionRecord {
                tx_id: 1,
                tx_type: TransactionType::Deposit,
                from_user_id: 0,
                to_user_id: 100,
                amount: 5000,
                timestamp: 1234567890,
                status: TransactionStatus::Success,
                description: "Test deposit".to_string(),
            },
            TransactionRecord {
                tx_id: 2,
                tx_type: TransactionType::Transfer,
                from_user_id: 100,
                to_user_id: 200,
                amount: -1000,
                timestamp: 1234567900,
                status: TransactionStatus::Pending,
                description: "Test \"quoted\" description".to_string(),
            },
        ];

        // Write to CSV
        let mut output = Vec::new();
        CsvSerializer::write(&records, &mut output).unwrap();

        // Read back
        let mut cursor = Cursor::new(output);
        let parsed = CsvParser::parse(&mut cursor).unwrap();

        assert_eq!(records.len(), parsed.len());
        assert_eq!(records[0].description, parsed[0].description);
        assert_eq!(records[1].description, parsed[1].description);
    }

    #[test]
    fn test_escape_csv_field() {
        assert_eq!(CsvSerializer::escape_csv_field("simple"), "simple");
        assert_eq!(
            CsvSerializer::escape_csv_field("with,comma"),
            "\"with,comma\""
        );
        assert_eq!(
            CsvSerializer::escape_csv_field("with\"quote"),
            "\"with\"\"quote\""
        );
        assert_eq!(
            CsvSerializer::escape_csv_field("with\nnewline"),
            "\"with\nnewline\""
        );
    }

    #[test]
    fn test_parse_csv_fields() {
        let line = r#"1,DEPOSIT,0,100,5000,1234567890,SUCCESS,"Test description""#;
        let fields = CsvParser::parse_csv_fields(line, 1).unwrap();

        assert_eq!(fields.len(), 8);
        assert_eq!(fields[0], "1");
        assert_eq!(fields[1], "DEPOSIT");
        assert_eq!(fields[7], "Test description");
    }

    #[test]
    fn test_parse_csv_fields_with_escaped_quotes() {
        let line = r#"2,TRANSFER,100,200,-1000,1234567900,PENDING,"Test ""quoted"" description""#;
        let fields = CsvParser::parse_csv_fields(line, 1).unwrap();

        assert_eq!(fields.len(), 8);
        assert_eq!(fields[7], "Test \"quoted\" description");
    }

    #[test]
    fn test_parse_u64_field() {
        assert_eq!(CsvParser::parse_u64_field("123", "TEST", 1).unwrap(), 123);

        // Test empty field
        let result = CsvParser::parse_u64_field("", "TEST", 1);
        assert!(matches!(result, Err(ParseError::InvalidFieldValue { .. })));

        // Test invalid number
        let result = CsvParser::parse_u64_field("abc", "TEST", 1);
        assert!(matches!(result, Err(ParseError::InvalidFieldValue { .. })));
    }

    #[test]
    fn test_parse_i64_field() {
        assert_eq!(CsvParser::parse_i64_field("123", "TEST", 1).unwrap(), 123);
        assert_eq!(CsvParser::parse_i64_field("-456", "TEST", 1).unwrap(), -456);
    }
}
