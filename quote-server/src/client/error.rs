//! Ошибки работы с клиентами.
//!
//! Разделение ошибок на категории:
//! 1. Ошибки регистрации
//! 2. Ошибки отправки данных
//! 3. Ошибки таймаутов
//! 4. Ошибки валидации

use thiserror::Error;

/// Основной тип ошибок клиентов
#[derive(Debug, Error)]
pub enum ClientError {
    #[error("Ошибка регистрации: {0}")]
    Registration(#[from] ClientRegistrationError),
    #[error("Ошибка таймаута: {0}")]
    Timeout(#[from] ClientTimeoutError),
    #[error("Ошибка отправки: {0}")]
    Send(String),
    #[error("Клиент не найден: {0}")]
    NotFound(u64),
    #[error("Ошибка валидации: {0}")]
    Validation(String),
}

/// Ошибки регистрации клиентов
#[derive(Debug, Error)]
pub enum ClientRegistrationError {
    #[error("Не удалось создать сокет: {0}")]
    SocketCreation(String),
    #[error("Превышен лимит клиентов: {0}")]
    ClientLimit(usize),
    #[error("Неверный список тикеров: {0}")]
    InvalidTickers(String),
    #[error("Неподдерживаемый тикер: {0}")]
    UnsupportedTicker(String),
    #[error("Недопустимый адрес: {0}")]
    InvalidAddress(String),
}

/// Ошибки таймаутов клиентов
#[derive(Debug, Error)]
pub enum ClientTimeoutError {
    #[error("Клиент превысил таймаут: {0}")]
    ClientTimedOut(u64),
    #[error("Неактивный клиент: {0}")]
    InactiveClient(u64),
    #[error("Повторное подключение не разрешено: {0}")]
    ReconnectionNotAllowed(u64),
}
