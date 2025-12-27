//! Модуль определяющий структуры данных для финансовых транзакций.
//!
//! Содержит определения типов транзакций, статусов и основной структуры записи.

use std::fmt;

/// Тип финансовой транзакции.
/// # Варианты
/// Deposit - Деньги внесены на счет
/// Transfer - Деньги переведены между счетами
/// Withdrawal - Деньги сняты со счета

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransactionType {
    /// Money deposited into an account
    Deposit,
    /// Money transferred between accounts
    Transfer,
    /// Money withdrawn from an account
    Withdrawal,
}

impl TransactionType {
    /// Возвращает строковое представление типа транзакции.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Deposit => "DEPOSIT",
            Self::Transfer => "TRANSFER",
            Self::Withdrawal => "WITHDRAWAL",
        }
    }

    /// Конвертирует тип транзакции в байт для бинарного формата.
    #[must_use]
    pub const fn to_byte(self) -> u8 {
        match self {
            Self::Deposit => 0,
            Self::Transfer => 1,
            Self::Withdrawal => 2,
        }
    }

    /// Восстанавливает тип транзакции из байта.
    #[must_use]
    pub const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Deposit),
            1 => Some(Self::Transfer),
            2 => Some(Self::Withdrawal),
            _ => None,
        }
    }
}

impl fmt::Display for TransactionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for TransactionType {
    type Err = crate::error::ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_uppercase().as_str() {
            "DEPOSIT" => Ok(Self::Deposit),
            "TRANSFER" => Ok(Self::Transfer),
            "WITHDRAWAL" => Ok(Self::Withdrawal),
            _ => Err(crate::error::ParseError::InvalidTransactionType(
                s.to_string(),
            )),
        }
    }
}

/// Статус транзакции.
/// # Варианты
/// Success - Транзакция успешно завершена
/// Failure - Транзакция не удалась
/// Pending - Транзакция ожидает завершения

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransactionStatus {
    /// Transaction completed successfully
    Success,
    /// Transaction failed to complete
    Failure,
    /// Transaction is pending completion
    Pending,
}

impl TransactionStatus {
    /// Возвращает строковое представление статуса транзакции.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Success => "SUCCESS",
            Self::Failure => "FAILURE",
            Self::Pending => "PENDING",
        }
    }

    /// Конвертирует статус транзакции в байт для бинарного формата.
    #[must_use]
    pub const fn to_byte(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::Failure => 1,
            Self::Pending => 2,
        }
    }

    /// Восстанавливает статус транзакции из байта.
    #[must_use]
    pub const fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Success),
            1 => Some(Self::Failure),
            2 => Some(Self::Pending),
            _ => None,
        }
    }
}

impl fmt::Display for TransactionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for TransactionStatus {
    type Err = crate::error::ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_uppercase().as_str() {
            "SUCCESS" => Ok(Self::Success),
            "FAILURE" => Ok(Self::Failure),
            "PENDING" => Ok(Self::Pending),
            _ => Err(crate::error::ParseError::InvalidStatus(s.to_string())),
        }
    }
}

/// Запись финансовой транзакции.
/// Содержит всю информацию о финансовой операции.

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransactionRecord {
    /// Unique transaction identifier
    pub tx_id: u64,
    /// The type of transaction
    pub tx_type: TransactionType,
    /// The sender's user ID. For deposits, this is 0.
    pub from_user_id: u64,
    /// The receiver's user ID. For withdrawals, this is 0.
    pub to_user_id: u64,
    /// Transaction amount in smallest currency unit (e.g., cents for USD)
    pub amount: i64,
    /// Unix timestamp in milliseconds
    pub timestamp: u64,
    /// Current status of the transaction
    pub status: TransactionStatus,
    /// Human-readable description of the transaction
    pub description: String,
}

impl TransactionRecord {
    /// Создает новую запись транзакции.
    /// # Поля
    /// tx_id - Уникальный идентификатор транзакции
    /// tx_type - Тип транзакции
    /// from_user_id - ID пользователя-отправителя
    /// to_user_id - ID пользователя-получателя
    /// amount - Сумма в наименьшей единице валюты
    /// timestamp - длительность в миллисекундах
    /// status - Статус транзакции
    /// description - Описание транзакции

    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tx_id: u64,
        tx_type: TransactionType,
        from_user_id: u64,
        to_user_id: u64,
        amount: i64,
        timestamp: u64,
        status: TransactionStatus,
        description: String,
    ) -> Self {
        Self {
            tx_id,
            tx_type,
            from_user_id,
            to_user_id,
            amount,
            timestamp,
            status,
            description,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transaction_type_from_str() {
        assert_eq!(
            "DEPOSIT".parse::<TransactionType>().unwrap(),
            TransactionType::Deposit
        );
        assert_eq!(
            "deposit".parse::<TransactionType>().unwrap(),
            TransactionType::Deposit
        );
        assert_eq!(
            "Deposit".parse::<TransactionType>().unwrap(),
            TransactionType::Deposit
        );

        assert_eq!(
            "TRANSFER".parse::<TransactionType>().unwrap(),
            TransactionType::Transfer
        );
        assert_eq!(
            "WITHDRAWAL".parse::<TransactionType>().unwrap(),
            TransactionType::Withdrawal
        );

        assert!("INVALID".parse::<TransactionType>().is_err());
        assert!("".parse::<TransactionType>().is_err());
    }

    #[test]
    fn test_transaction_type_to_byte() {
        assert_eq!(TransactionType::Deposit.to_byte(), 0);
        assert_eq!(TransactionType::Transfer.to_byte(), 1);
        assert_eq!(TransactionType::Withdrawal.to_byte(), 2);
    }

    #[test]
    fn test_transaction_type_from_byte() {
        assert_eq!(
            TransactionType::from_byte(0),
            Some(TransactionType::Deposit)
        );
        assert_eq!(
            TransactionType::from_byte(1),
            Some(TransactionType::Transfer)
        );
        assert_eq!(
            TransactionType::from_byte(2),
            Some(TransactionType::Withdrawal)
        );
        assert_eq!(TransactionType::from_byte(3), None);
        assert_eq!(TransactionType::from_byte(255), None);
    }

    #[test]
    fn test_transaction_type_display() {
        assert_eq!(TransactionType::Deposit.to_string(), "DEPOSIT");
        assert_eq!(TransactionType::Transfer.to_string(), "TRANSFER");
        assert_eq!(TransactionType::Withdrawal.to_string(), "WITHDRAWAL");
    }

    #[test]
    fn test_transaction_status_from_str() {
        assert_eq!(
            "SUCCESS".parse::<TransactionStatus>().unwrap(),
            TransactionStatus::Success
        );
        assert_eq!(
            "success".parse::<TransactionStatus>().unwrap(),
            TransactionStatus::Success
        );
        assert_eq!(
            "Success".parse::<TransactionStatus>().unwrap(),
            TransactionStatus::Success
        );

        assert_eq!(
            "FAILURE".parse::<TransactionStatus>().unwrap(),
            TransactionStatus::Failure
        );
        assert_eq!(
            "PENDING".parse::<TransactionStatus>().unwrap(),
            TransactionStatus::Pending
        );

        assert!("INVALID".parse::<TransactionStatus>().is_err());
        assert!("".parse::<TransactionStatus>().is_err());
    }

    #[test]
    fn test_transaction_status_to_byte() {
        assert_eq!(TransactionStatus::Success.to_byte(), 0);
        assert_eq!(TransactionStatus::Failure.to_byte(), 1);
        assert_eq!(TransactionStatus::Pending.to_byte(), 2);
    }

    #[test]
    fn test_transaction_status_from_byte() {
        assert_eq!(
            TransactionStatus::from_byte(0),
            Some(TransactionStatus::Success)
        );
        assert_eq!(
            TransactionStatus::from_byte(1),
            Some(TransactionStatus::Failure)
        );
        assert_eq!(
            TransactionStatus::from_byte(2),
            Some(TransactionStatus::Pending)
        );
        assert_eq!(TransactionStatus::from_byte(3), None);
        assert_eq!(TransactionStatus::from_byte(255), None);
    }

    #[test]
    fn test_transaction_status_display() {
        assert_eq!(TransactionStatus::Success.to_string(), "SUCCESS");
        assert_eq!(TransactionStatus::Failure.to_string(), "FAILURE");
        assert_eq!(TransactionStatus::Pending.to_string(), "PENDING");
    }

    #[test]
    fn test_transaction_record_new() {
        let record = TransactionRecord::new(
            123,
            TransactionType::Transfer,
            456,
            789,
            -1000,
            1234567890,
            TransactionStatus::Pending,
            "Test transfer".to_string(),
        );

        assert_eq!(record.tx_id, 123);
        assert_eq!(record.tx_type, TransactionType::Transfer);
        assert_eq!(record.from_user_id, 456);
        assert_eq!(record.to_user_id, 789);
        assert_eq!(record.amount, -1000);
        assert_eq!(record.timestamp, 1234567890);
        assert_eq!(record.status, TransactionStatus::Pending);
        assert_eq!(record.description, "Test transfer");
    }

    #[test]
    fn test_transaction_record_equality() {
        let record1 = TransactionRecord::new(
            1,
            TransactionType::Deposit,
            0,
            100,
            5000,
            1234567890,
            TransactionStatus::Success,
            "Deposit".to_string(),
        );

        let record2 = TransactionRecord::new(
            1,
            TransactionType::Deposit,
            0,
            100,
            5000,
            1234567890,
            TransactionStatus::Success,
            "Deposit".to_string(),
        );

        let record3 = TransactionRecord::new(
            2, // Different ID
            TransactionType::Deposit,
            0,
            100,
            5000,
            1234567890,
            TransactionStatus::Success,
            "Deposit".to_string(),
        );

        assert_eq!(record1, record2);
        assert_ne!(record1, record3);
    }

    #[test]
    fn test_transaction_record_hash() {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let record1 = TransactionRecord::new(
            1,
            TransactionType::Deposit,
            0,
            100,
            5000,
            1234567890,
            TransactionStatus::Success,
            "Deposit".to_string(),
        );

        let record2 = TransactionRecord::new(
            1,
            TransactionType::Deposit,
            0,
            100,
            5000,
            1234567890,
            TransactionStatus::Success,
            "Deposit".to_string(),
        );

        let mut hasher1 = DefaultHasher::new();
        record1.hash(&mut hasher1);
        let hash1 = hasher1.finish();

        let mut hasher2 = DefaultHasher::new();
        record2.hash(&mut hasher2);
        let hash2 = hasher2.finish();

        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_transaction_record_debug() {
        let record = TransactionRecord::new(
            1,
            TransactionType::Deposit,
            0,
            100,
            5000,
            1234567890,
            TransactionStatus::Success,
            "Test".to_string(),
        );

        let debug_output = format!("{:?}", record);
        assert!(debug_output.contains("tx_id: 1"));
        assert!(debug_output.contains("Deposit"));
        assert!(debug_output.contains("Success"));
    }

    #[test]
    fn test_transaction_type_as_str() {
        assert_eq!(TransactionType::Deposit.as_str(), "DEPOSIT");
        assert_eq!(TransactionType::Transfer.as_str(), "TRANSFER");
        assert_eq!(TransactionType::Withdrawal.as_str(), "WITHDRAWAL");
    }

    #[test]
    fn test_transaction_status_as_str() {
        assert_eq!(TransactionStatus::Success.as_str(), "SUCCESS");
        assert_eq!(TransactionStatus::Failure.as_str(), "FAILURE");
        assert_eq!(TransactionStatus::Pending.as_str(), "PENDING");
    }

    #[test]
    fn test_edge_cases() {
        // Максимальные значения
        let max_record = TransactionRecord::new(
            u64::MAX,
            TransactionType::Transfer,
            u64::MAX,
            u64::MAX,
            i64::MAX,
            u64::MAX,
            TransactionStatus::Failure,
            "Max values".to_string(),
        );

        assert_eq!(max_record.tx_id, u64::MAX);
        assert_eq!(max_record.amount, i64::MAX);

        // Минимальные значения
        let min_record = TransactionRecord::new(
            0,
            TransactionType::Deposit,
            0,
            0,
            i64::MIN,
            0,
            TransactionStatus::Success,
            String::new(),
        );

        assert_eq!(min_record.tx_id, 0);
        assert_eq!(min_record.amount, i64::MIN);
        assert_eq!(min_record.description, "");
    }
}
