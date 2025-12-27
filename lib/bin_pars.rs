pub const MAGIC: [u8; 4] = [0x59, 0x50, 0x42, 0x4E];
const MIN_BODY_SIZE: usize = 8 + 1 + 8 + 8 + 8 + 8 + 1 + 4;

use crate::error::{ParseError, Result};
use crate::record::{TransactionRecord, TransactionStatus, TransactionType};
use std::io::{Read, Write};

/// Offsets for fields in the binary record body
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
    /// Get the offset as usize
    fn as_usize(self) -> usize {
        self as usize // получаем длинну коллекции
    }

    /// Get the size of each field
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
        } // от назначение поля получаем его размер
    }

    /// Get the end offset of the field
    fn end(self) -> usize {
        self.as_usize() + self.field_size() // конец поля
    }
}

/// Serializer for binary format transaction data.
pub struct BinSerializer;

impl BinSerializer {
    /// Write transaction records to any writer in binary format.
    pub fn write<W: Write>(records: &[TransactionRecord], writer: &mut W) -> Result<()> {
        for record in records {
            Self::write_record(record, writer)?;
        }
        Ok(())
    }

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

/// Parser for binary format transaction data.
pub struct BinParser;

impl BinParser {
    /// Parse binary format data from any reader into transaction records.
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

    /// Parse a single record from a buffer slice starting at given offset
    fn parse_record_from_slice(buffer: &[u8], offset: usize) -> Result<(TransactionRecord, usize)> {
        let header_slice = Self::get_slice(buffer, offset, 8)?;
        let body_size = Self::check_header(header_slice)? as usize;

        let body_offset = offset + 8;
        let body_slice = Self::get_slice(buffer, body_offset, body_size)?;

        let record = Self::parse_body(body_slice)?;
        let next_offset = body_offset + body_size;

        Ok((record, next_offset))
    }

    /// Safely get a slice of bytes from buffer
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

    /// Check header (MAGIC + size)
    fn check_header(header: &[u8]) -> Result<u32> {
        // Check MAGIC bytes
        if header[0..4] != MAGIC {
            let magic_bytes = &header[0..4];
            return Err(ParseError::InvalidMagic([
                magic_bytes[0],
                magic_bytes[1],
                magic_bytes[2],
                magic_bytes[3],
            ]));
        }

        // Parse size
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

    /// Parse body of a record using BodyOffset enum for clear field boundaries
    fn parse_body(body: &[u8]) -> Result<TransactionRecord> {
        if body.len() < MIN_BODY_SIZE {
            return Err(ParseError::InvalidFormat(format!(
                "Body too small: expected at least {} bytes, got {} bytes",
                MIN_BODY_SIZE,
                body.len()
            )));
        }

        // Parse fixed fields using BodyOffset enum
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

        // Parse description length
        let desc_len = Self::parse_u32(Self::get_field_slice(body, BodyOffset::DescLen)?)? as usize;

        // Parse description (variable length)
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

    /// Helper to get a field slice using BodyOffset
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

    /// Parse UTF-8 string from bytes
    fn parse_string(bytes: &[u8]) -> Result<String> {
        String::from_utf8(bytes.to_vec())
            .map_err(|e| ParseError::InvalidFormat(format!("Invalid UTF-8: {}", e)))
    }

    /// Parse u32 from big-endian bytes
    fn parse_u32(bytes: &[u8]) -> Result<u32> {
        let array: [u8; 4] = bytes
            .try_into()
            .map_err(|_| ParseError::InvalidFormat("Failed to parse u32".to_string()))?;
        Ok(u32::from_be_bytes(array))
    }

    /// Parse u64 from big-endian bytes
    fn parse_u64(bytes: &[u8]) -> Result<u64> {
        let array: [u8; 8] = bytes
            .try_into()
            .map_err(|_| ParseError::InvalidFormat("Failed to parse u64".to_string()))?;
        Ok(u64::from_be_bytes(array))
    }

    /// Parse i64 from big-endian bytes
    fn parse_i64(bytes: &[u8]) -> Result<i64> {
        let array: [u8; 8] = bytes
            .try_into()
            .map_err(|_| ParseError::InvalidFormat("Failed to parse i64".to_string()))?;
        Ok(i64::from_be_bytes(array))
    }
}
