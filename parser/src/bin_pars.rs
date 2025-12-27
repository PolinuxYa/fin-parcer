//! Модуль для работы с бинарным форматом транзакций.
//!
//! Бинарный формат использует следующую структуру:
//! - 4 байта: магические байты `0x59 0x50 0x42 0x4E` ("YPBN")
//! - 4 байта: размер тела записи (big-endian)
//! - Тело записи (фиксированные поля + переменная длина описания)

use crate::error::{ParseError, Result};
use crate::record::{TransactionRecord, TransactionStatus, TransactionType};
use std::io::{Read, Write};

/// Магические байты для идентификации бинарного формата.
///
/// Значение: `[0x59, 0x50, 0x42, 0x4E]` (ASCII "YPBN")
pub const MAGIC: [u8; 4] = [0x59, 0x50, 0x42, 0x4E];

const MIN_BODY_SIZE: usize = 8 + 1 + 8 + 8 + 8 + 8 + 1 + 4;

/// Смещения полей в теле бинарной записи.
#[derive(Debug, Clone, Copy)]
enum BodyOffset {
    TxId = 0,
    TxType = 8,
    FromUserId = 9,
    ToUserId = 17,
    Amount = 25,
    Timestamp = 33,
    Status = 41,
    DescLen = 42,
}

impl BodyOffset {
    /// Получает смещение как usize.
    fn as_usize(self) -> usize {
        self as usize
    }

    /// Получает размер каждого поля.
    fn field_size(self) -> usize {
        match self {
            BodyOffset::TxId => 8,
            BodyOffset::TxType => 1,
            BodyOffset::FromUserId => 8,
            BodyOffset::ToUserId => 8,
            BodyOffset::Amount => 8,
            BodyOffset::Timestamp => 8,
            BodyOffset::Status => 1,
            BodyOffset::DescLen => 4,
        }
    }

    /// Получает конечное смещение поля.
    fn end(self) -> usize {
        self.as_usize() + self.field_size()
    }
}

/// Сериализатор для данных транзакций в бинарном формате.
pub struct BinSerializer;

impl BinSerializer {
    /// Записывает записи транзакций в любой поток в бинарном формате.
    /// # Аргументы
    /// records - Список транзакций для записи
    /// writer - Назначение для записи
    /// # Возвмращает
    /// Ok(()) при успешной записи или ошибку.

    pub fn write<W: Write>(records: &[TransactionRecord], writer: &mut W) -> Result<()> {
        for record in records {
            Self::write_record(record, writer)?;
        }
        Ok(())
    }

    /// Записывает одну запись в бинарном формате.
    fn write_record<W: Write>(record: &TransactionRecord, writer: &mut W) -> Result<()> {
        let desc_bytes = record.description.as_bytes();
        let body_size = MIN_BODY_SIZE + desc_bytes.len();

        writer.write_all(&MAGIC)?;
        writer.write_all(&(body_size as u32).to_be_bytes())?;

        writer.write_all(&record.tx_id.to_be_bytes())?;
        writer.write_all(&[record.tx_type.to_byte()])?;
        writer.write_all(&record.from_user_id.to_be_bytes())?;
        writer.write_all(&record.to_user_id.to_be_bytes())?;
        writer.write_all(&record.amount.to_be_bytes())?;
        writer.write_all(&record.timestamp.to_be_bytes())?;
        writer.write_all(&[record.status.to_byte()])?;
        writer.write_all(&(desc_bytes.len() as u32).to_be_bytes())?;
        writer.write_all(desc_bytes)?;

        Ok(())
    }
}

/// Парсер для данных транзакций в бинарном формате.
pub struct BinParser;

impl BinParser {
    /// Парсит данные бинарного формата из любого поток в записи транзакций.
    /// # Аргументы
    /// reader - Источник бинарных данных
    /// # Возвращает
    /// Вектор `TransactionRecord` или ошибку парсинга.
    pub fn parse<R: Read>(reader: &mut R) -> Result<Vec<TransactionRecord>> {
        let mut buffer = Vec::new();
        reader.read_to_end(&mut buffer)?;

        let mut offset = 0;
        let mut records = Vec::new();

        while offset < buffer.len() {
            let (record, new_offset) = Self::parse_record_from_slice(&buffer, offset)?;
            records.push(record);
            offset = new_offset;
        }

        Ok(records)
    }

    /// Парсит одну запись из среза буфера, начиная с заданного смещения.
    fn parse_record_from_slice(buffer: &[u8], offset: usize) -> Result<(TransactionRecord, usize)> {
        let header_slice = Self::get_slice(buffer, offset, 8)?;
        let body_size = Self::check_header(header_slice)? as usize;

        let body_offset = offset + 8;
        let body_slice = Self::get_slice(buffer, body_offset, body_size)?;

        let record = Self::parse_body(body_slice)?;
        let next_offset = body_offset + body_size;

        Ok((record, next_offset))
    }

    /// Безопасно получает срез байтов из буфера.
    fn get_slice(buffer: &[u8], offset: usize, n: usize) -> Result<&[u8]> {
        let end = offset + n;

        if buffer.len() < end {
            let remaining = buffer.len().saturating_sub(offset);
            return Err(ParseError::InvalidFormat(format!(
                "Failed to get slice: offset={}, requested={}, remaining={}",
                offset, n, remaining
            )));
        }

        Ok(&buffer[offset..end])
    }

    /// Проверяет заголовок (MAGIC + размер).
    fn check_header(header: &[u8]) -> Result<u32> {
        // Проверяем магические байты
        if header[0..4] != MAGIC {
            let magic_bytes = &header[0..4];
            return Err(ParseError::InvalidMagic([
                magic_bytes[0],
                magic_bytes[1],
                magic_bytes[2],
                magic_bytes[3],
            ]));
        }

        // Парсим размер
        let size_bytes: [u8; 4] = header[4..8]
            .try_into()
            .map_err(|_| ParseError::InvalidFormat("Failed to read record size".to_string()))?;

        let size = u32::from_be_bytes(size_bytes);

        if size < MIN_BODY_SIZE as u32 {
            return Err(ParseError::InvalidFormat(format!(
                "Record size {} is too small (minimum {})",
                size, MIN_BODY_SIZE
            )));
        }

        Ok(size)
    }

    /// Парсит тело записи, используя BodyOffset для четких границ полей.
    fn parse_body(body: &[u8]) -> Result<TransactionRecord> {
        if body.len() < MIN_BODY_SIZE {
            return Err(ParseError::InvalidFormat(format!(
                "Body too small: expected at least {} bytes, got {} bytes",
                MIN_BODY_SIZE,
                body.len()
            )));
        }

        // Парсим фиксированные поля, используя BodyOffset
        let tx_id = Self::parse_u64(Self::get_field_slice(body, BodyOffset::TxId)?)?;

        let tx_type_byte = body[BodyOffset::TxType.as_usize()];
        let tx_type = TransactionType::from_byte(tx_type_byte)
            .ok_or_else(|| ParseError::InvalidTransactionType(tx_type_byte.to_string()))?;

        let from_user_id = Self::parse_u64(Self::get_field_slice(body, BodyOffset::FromUserId)?)?;

        let to_user_id = Self::parse_u64(Self::get_field_slice(body, BodyOffset::ToUserId)?)?;

        let amount = Self::parse_i64(Self::get_field_slice(body, BodyOffset::Amount)?)?;

        let timestamp = Self::parse_u64(Self::get_field_slice(body, BodyOffset::Timestamp)?)?;

        let status_byte = body[BodyOffset::Status.as_usize()];
        let status = TransactionStatus::from_byte(status_byte)
            .ok_or_else(|| ParseError::InvalidStatus(status_byte.to_string()))?;

        // Парсим длину описания
        let desc_len = Self::parse_u32(Self::get_field_slice(body, BodyOffset::DescLen)?)? as usize;

        // Парсим описание (переменная длина)
        let description_start = BodyOffset::DescLen.end();
        let description_end = description_start + desc_len;

        if description_end > body.len() {
            return Err(ParseError::InvalidFormat(format!(
                "Description length {} exceeds body size {}",
                desc_len,
                body.len() - description_start
            )));
        }

        let description = if desc_len == 0 {
            String::new()
        } else {
            Self::parse_string(&body[description_start..description_end])?
        };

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

    /// Вспомогательная функция для получения среза поля, используя BodyOffset.
    fn get_field_slice<'a>(body: &'a [u8], offset: BodyOffset) -> Result<&'a [u8]> {
        let start = offset.as_usize();
        let end = offset.end();

        if end > body.len() {
            return Err(ParseError::InvalidFormat(format!(
                "Field at offset {} (size {}) exceeds body size {}",
                start,
                offset.field_size(),
                body.len()
            )));
        }

        Ok(&body[start..end])
    }

    /// Парсит UTF-8 строку из байтов.
    fn parse_string(bytes: &[u8]) -> Result<String> {
        String::from_utf8(bytes.to_vec())
            .map_err(|e| ParseError::InvalidFormat(format!("Invalid UTF-8: {}", e)))
    }

    /// Парсит u32 из байтов big-endian.
    fn parse_u32(bytes: &[u8]) -> Result<u32> {
        let array: [u8; 4] = bytes
            .try_into()
            .map_err(|_| ParseError::InvalidFormat("Failed to parse u32".to_string()))?;
        Ok(u32::from_be_bytes(array))
    }

    /// Парсит u64 из байтов big-endian.
    fn parse_u64(bytes: &[u8]) -> Result<u64> {
        let array: [u8; 8] = bytes
            .try_into()
            .map_err(|_| ParseError::InvalidFormat("Failed to parse u64".to_string()))?;
        Ok(u64::from_be_bytes(array))
    }

    /// Парсит i64 из байтов big-endian.
    fn parse_i64(bytes: &[u8]) -> Result<i64> {
        let array: [u8; 8] = bytes
            .try_into()
            .map_err(|_| ParseError::InvalidFormat("Failed to parse i64".to_string()))?;
        Ok(i64::from_be_bytes(array))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{TransactionStatus, TransactionType};
    use std::io::Cursor;

    #[test]
    fn test_bin_serialize_deserialize() {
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
                description: "Transfer to savings".to_string(),
            },
        ];

        // Сериализуем
        let mut writer = Cursor::new(Vec::new());
        BinSerializer::write(&records, &mut writer).unwrap();
        let binary_data = writer.into_inner();

        // Десериализуем
        let mut reader = Cursor::new(binary_data);
        let parsed = BinParser::parse(&mut reader).unwrap();

        assert_eq!(records.len(), parsed.len());
        assert_eq!(records[0].tx_id, parsed[0].tx_id);
        assert_eq!(records[0].description, parsed[0].description);
        assert_eq!(records[1].amount, parsed[1].amount);
        assert_eq!(records[1].status, parsed[1].status);
    }

    #[test]
    fn test_bin_empty_description() {
        let record = TransactionRecord {
            tx_id: 3,
            tx_type: TransactionType::Withdrawal,
            from_user_id: 200,
            to_user_id: 0,
            amount: -500,
            timestamp: 1234567910,
            status: TransactionStatus::Failure,
            description: String::new(), // Пустое описание
        };

        let mut writer = Cursor::new(Vec::new());
        BinSerializer::write(&[record.clone()], &mut writer).unwrap();

        let mut reader = Cursor::new(writer.into_inner());
        let parsed = BinParser::parse(&mut reader).unwrap();

        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].description, "");
    }

    #[test]
    fn test_bin_large_description() {
        let description = "A".repeat(1000); // Длинное описание
        let record = TransactionRecord {
            tx_id: 4,
            tx_type: TransactionType::Deposit,
            from_user_id: 0,
            to_user_id: 300,
            amount: 10000,
            timestamp: 1234567920,
            status: TransactionStatus::Success,
            description,
        };

        let mut writer = Cursor::new(Vec::new());
        BinSerializer::write(&[record.clone()], &mut writer).unwrap();

        let mut reader = Cursor::new(writer.into_inner());
        let parsed = BinParser::parse(&mut reader).unwrap();

        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].description.len(), 1000);
    }

    #[test]
    fn test_bin_invalid_magic() {
        let invalid_data = vec![0x00, 0x00, 0x00, 0x00]; // Неверные магические байты
        let mut reader = Cursor::new(invalid_data);
        let result = BinParser::parse(&mut reader);

        assert!(matches!(result, Err(ParseError::InvalidMagic(_))));
    }

    #[test]
    fn test_bin_corrupted_data() {
        // Создаем валидные данные
        let record = TransactionRecord {
            tx_id: 5,
            tx_type: TransactionType::Deposit,
            from_user_id: 0,
            to_user_id: 400,
            amount: 1500,
            timestamp: 1234567930,
            status: TransactionStatus::Success,
            description: "Test".to_string(),
        };

        let mut writer = Cursor::new(Vec::new());
        BinSerializer::write(&[record], &mut writer).unwrap();
        let mut valid_data = writer.into_inner();

        // Коррумпируем данные (обрезаем конец)
        valid_data.truncate(valid_data.len() - 10);

        let mut reader = Cursor::new(valid_data);
        let result = BinParser::parse(&mut reader);

        assert!(matches!(result, Err(ParseError::InvalidFormat(_))));
    }

    #[test]
    fn test_bin_multiple_records() {
        let records: Vec<TransactionRecord> = (0..10)
            .map(|i| TransactionRecord {
                tx_id: i as u64,
                tx_type: if i % 3 == 0 {
                    TransactionType::Deposit
                } else if i % 3 == 1 {
                    TransactionType::Transfer
                } else {
                    TransactionType::Withdrawal
                },
                from_user_id: i * 10,
                to_user_id: i * 10 + 5,
                amount: (i as i64) * 100,
                timestamp: 1234567000 + i as u64,
                status: if i % 2 == 0 {
                    TransactionStatus::Success
                } else {
                    TransactionStatus::Pending
                },
                description: format!("Transaction {}", i),
            })
            .collect();

        let mut writer = Cursor::new(Vec::new());
        BinSerializer::write(&records, &mut writer).unwrap();

        let mut reader = Cursor::new(writer.into_inner());
        let parsed = BinParser::parse(&mut reader).unwrap();

        assert_eq!(records.len(), parsed.len());
        for i in 0..records.len() {
            assert_eq!(records[i].tx_id, parsed[i].tx_id);
            assert_eq!(records[i].description, parsed[i].description);
        }
    }

    #[test]
    fn test_bin_edge_cases() {
        // Максимальные значения
        let record = TransactionRecord {
            tx_id: u64::MAX,
            tx_type: TransactionType::Transfer,
            from_user_id: u64::MAX,
            to_user_id: u64::MAX,
            amount: i64::MAX,
            timestamp: u64::MAX,
            status: TransactionStatus::Failure,
            description: "Max values".to_string(),
        };

        let mut writer = Cursor::new(Vec::new());
        BinSerializer::write(&[record.clone()], &mut writer).unwrap();

        let mut reader = Cursor::new(writer.into_inner());
        let parsed = BinParser::parse(&mut reader).unwrap();

        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].tx_id, u64::MAX);
        assert_eq!(parsed[0].amount, i64::MAX);
    }

    #[test]
    fn test_bin_check_header_valid() {
        let mut header = Vec::new();
        header.extend_from_slice(&MAGIC);
        header.extend_from_slice(&(MIN_BODY_SIZE as u32).to_be_bytes());

        let result = BinParser::check_header(&header);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), MIN_BODY_SIZE as u32);
    }

    #[test]
    fn test_bin_check_header_invalid_magic() {
        let mut header = Vec::new();
        header.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // Неверные магические байты
        header.extend_from_slice(&(MIN_BODY_SIZE as u32).to_be_bytes());

        let result = BinParser::check_header(&header);
        assert!(matches!(result, Err(ParseError::InvalidMagic(_))));
    }

    #[test]
    fn test_bin_check_header_too_small() {
        let mut header = Vec::new();
        header.extend_from_slice(&MAGIC);
        header.extend_from_slice(&((MIN_BODY_SIZE - 1) as u32).to_be_bytes()); // Слишком маленький размер

        let result = BinParser::check_header(&header);
        assert!(matches!(result, Err(ParseError::InvalidFormat(_))));
    }
}
