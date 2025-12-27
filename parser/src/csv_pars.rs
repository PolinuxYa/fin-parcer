use crate::error::{ParseError, Result};
use crate::record::TransactionRecord;
use std::io::{BufRead, BufReader, Read, Write};

/// Заголовок CSV файла, который должен быть первой строкой.
const CSV_HEADER: &str =
    "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION";

/// CSV парсер для записей транзакций.
/// Этот парсер обрабатывает стандартный CSV формат:
/// - Значения, разделенные запятыми
/// - Двойные кавычки для экранирования полей
/// - Экранированные кавычки как двойные кавычки ("")
/// - Опциональное удаление пробелов
///

pub struct CsvParser;

impl CsvParser {
    /// Парсит данные в CSV формате из любого потока в записи транзакций.
    /// # Аргументы
    /// reader -  из которого будут прочитаны CSV данные
    /// # Возвращает
    /// Вектор записей транзакций или ошибку парсинга
    /// # Ошибки
    ///
    /// Возвращает `ParseError` если:
    /// - Файл пустой
    /// - Неверный заголовок
    /// - Неверное количество полей в строке
    /// - Некорректные значения полей
    /// - Незакрытые кавычки
    pub fn parse<R: Read>(reader: &mut R) -> Result<Vec<TransactionRecord>> {
        let buf_reader = BufReader::new(reader);
        let mut lines = buf_reader.lines();
        let mut records = Vec::new();

        // Чтение и валидация заголовка
        let header = lines
            .next()
            .ok_or_else(|| ParseError::InvalidFormat("Пустой CSV файл".to_string()))??;

        if header.trim() != CSV_HEADER {
            return Err(ParseError::InvalidCsvHeader {
                expected: CSV_HEADER.to_string(),
                actual: header,
            });
        }

        // Парсинг каждой записи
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

    /// Парсит одну строку CSV с корректной обработкой кавычек
    /// # Аргументы
    /// line - Строка CSV для парсинга
    /// line_num - Номер строки (для сообщений об ошибках)
    /// # Возвращает
    /// Запись транзакции или ошибку парсинга
    fn parse_line(line: &str, line_num: usize) -> Result<TransactionRecord> {
        let fields = Self::parse_csv_fields(line, line_num)?;

        if fields.len() != 8 {
            return Err(ParseError::InvalidFormat(format!(
                "Строка {}: ожидалось 8 полей, получено {}",
                line_num,
                fields.len()
            )));
        }

        // Парсинг каждого поля с использованием специфичных методов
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

    /// Парсит поля CSV с корректной обработкой кавычек и экранирования
    /// # Аргументы
    /// line - Строка CSV для парсинга
    /// line_num - Номер строки (для сообщений об ошибках)
    /// # Возвращает
    /// Вектор строк с распарсенными полями или ошибку парсинга
    /// # Алгоритм
    /// 1. Обработка кавычек: внутри кавычек запятые считаются частью поля
    /// 2. Экранирование: двойные кавычки ("") внутри кавычек трактуются как одна кавычка
    /// 3. Проверка на незакрытые кавычки
    fn parse_csv_fields(line: &str, line_num: usize) -> Result<Vec<String>> {
        let mut fields = Vec::new();
        let mut current_field = String::new();
        let mut chars = line.chars().peekable();
        let mut in_quotes = false;

        while let Some(ch) = chars.next() {
            match ch {
                '"' => {
                    if in_quotes {
                        // Проверка, является ли это экранированной кавычкой ("")
                        if chars.peek() == Some(&'"') {
                            chars.next(); // Пропустить вторую кавычку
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

        // Добавить последнее поле
        fields.push(current_field);

        // Проверка на незакрытые кавычки
        if in_quotes {
            return Err(ParseError::InvalidFormat(format!(
                "Строка {}: незакрытая кавычка",
                line_num
            )));
        }

        Ok(fields)
    }

    // Вспомогательные методы для парсинга специфичных типов полей

    /// Парсит поле u64 с корректной обработкой ошибок
    ///
    /// # Аргументы
    /// field - Строковое значение поля
    /// name - Имя поля (для сообщений об ошибках)
    /// line_num - Номер строки
    /// # Возвращает
    /// Распарсенное значение u64 или ошибку
    fn parse_u64_field(field: &str, name: &str, line_num: usize) -> Result<u64> {
        let trimmed = field.trim();
        if trimmed.is_empty() {
            return Err(ParseError::InvalidFieldValue {
                field: name.to_string(),
                message: format!("строка {}: поле не может быть пустым", line_num),
            });
        }

        trimmed
            .parse::<u64>()
            .map_err(|e| ParseError::InvalidFieldValue {
                field: name.to_string(),
                message: format!("строка {}: {}", line_num, e),
            })
    }

    /// Парсит поле i64 с корректной обработкой ошибок
    /// # Аргументы
    /// field - Строковое значение поля
    /// name - Имя поля (для сообщений об ошибках)
    /// line_num - Номер строки
    /// # Возвращает
    /// Распарсенное значение i64 или ошибку
    fn parse_i64_field(field: &str, name: &str, line_num: usize) -> Result<i64> {
        let trimmed = field.trim();
        if trimmed.is_empty() {
            return Err(ParseError::InvalidFieldValue {
                field: name.to_string(),
                message: format!("строка {}: поле не может быть пустым", line_num),
            });
        }

        trimmed
            .parse::<i64>()
            .map_err(|e| ParseError::InvalidFieldValue {
                field: name.to_string(),
                message: format!("строка {}: {}", line_num, e),
            })
    }

    /// Парсит поле TransactionType
    /// # Аргументы
    /// field - Строковое значение поля
    /// line_num - Номер строки
    /// # Возвращает
    /// Значение TransactionType или ошибку
    fn parse_transaction_type(
        field: &str,
        line_num: usize,
    ) -> Result<crate::record::TransactionType> {
        let trimmed = field.trim();
        if trimmed.is_empty() {
            return Err(ParseError::InvalidFieldValue {
                field: "TX_TYPE".to_string(),
                message: format!("строка {}: поле не может быть пустым", line_num),
            });
        }

        trimmed.parse().map_err(|e| ParseError::InvalidFieldValue {
            field: "TX_TYPE".to_string(),
            message: format!("строка {}: {}", line_num, e),
        })
    }

    /// Парсит поле TransactionStatus
    /// # Аргументы
    /// field - Строковое значение поля
    /// line_num - Номер строки
    /// # Возвращает
    /// Значение TransactionStatus или ошибку
    fn parse_status(field: &str, line_num: usize) -> Result<crate::record::TransactionStatus> {
        let trimmed = field.trim();
        if trimmed.is_empty() {
            return Err(ParseError::InvalidFieldValue {
                field: "STATUS".to_string(),
                message: format!("строка {}: поле не может быть пустым", line_num),
            });
        }

        trimmed.parse().map_err(|e| ParseError::InvalidFieldValue {
            field: "STATUS".to_string(),
            message: format!("строка {}: {}", line_num, e),
        })
    }
}

/// Сериализатор для записи записей транзакций в CSV формат.
///

pub struct CsvSerializer;

impl CsvSerializer {
    /// Записывает записи транзакций в любой поток в CSV формате.
    /// # Аргументы
    /// records - Срез записей транзакций для записи
    /// writer - Поток, в который будут записаны CSV данные
    /// # Возвращает
    /// Результат операции или ошибку записи

    pub fn write<W: Write>(records: &[TransactionRecord], writer: &mut W) -> Result<()> {
        writeln!(writer, "{}", CSV_HEADER)?;

        for record in records {
            Self::write_record(record, writer)?;
        }

        Ok(())
    }

    /// Записывает одну запись транзакции в CSV формате
    ///
    /// # Аргументы
    ///
    /// record- массив транзакции для записи
    /// writer - поток, в который будет записана строка
    fn write_record<W: Write>(record: &TransactionRecord, writer: &mut W) -> Result<()> {
        // Экранирование поля описания для CSV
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

    /// Экранирует поле для CSV формата
    /// # Аргументы
    /// field - Поле для экранирования
    /// # Возвращает
    /// Экранированную строку, готую для записи в CSV
    /// # Правила экранирования
    /// 1. Если поле содержит запятые, кавычки или переводы строк, оно оборачивается в кавычки
    /// 2. Кавычки внутри поля экранируются как двойные кавычки ("")
    fn escape_csv_field(field: &str) -> String {
        // Если поле содержит запятые, кавычки или переводы строк, его нужно обернуть в кавычки
        let needs_quoting = field.contains(',')
            || field.contains('"')
            || field.contains('\n')
            || field.contains('\r');

        if needs_quoting {
            // Экранирование кавычек путем их удвоения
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

        // Запись в CSV
        let mut output = Vec::new();
        CsvSerializer::write(&records, &mut output).unwrap();

        // Чтение обратно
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

        // Тест пустого поля
        let result = CsvParser::parse_u64_field("", "TEST", 1);
        assert!(matches!(result, Err(ParseError::InvalidFieldValue { .. })));

        // Тест некорректного числа
        let result = CsvParser::parse_u64_field("abc", "TEST", 1);
        assert!(matches!(result, Err(ParseError::InvalidFieldValue { .. })));
    }

    #[test]
    fn test_parse_i64_field() {
        assert_eq!(CsvParser::parse_i64_field("123", "TEST", 1).unwrap(), 123);
        assert_eq!(CsvParser::parse_i64_field("-456", "TEST", 1).unwrap(), -456);
    }
}
