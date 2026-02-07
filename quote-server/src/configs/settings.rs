//! Настройки сервера.
//!
//! Содержит структуры для хранения конфигурации сервера.
//! Отделяет настройки загрузки от внутренней конфигурации.

use std::net::SocketAddr;
use serde::{Serialize, Deserialize};
use thiserror::Error;

/// Настройки сервера (для десериализации)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerSettings {
    /// TCP адрес для привязки
    pub bind_addr: String,

    /// UDP адрес для ping сообщений
    pub ping_addr: String,

    /// Путь к файлу с тикерами
    pub ticker_file: Option<String>,

    /// Список тикеров (альтернатива файлу)
    pub tickers: Option<Vec<String>>,

    /// Таймаут ping в секундах
    pub ping_timeout_secs: u64,

    /// Максимальное количество клиентов
    pub max_clients: usize,

    /// Интервал генерации котировок в миллисекундах
    pub generation_interval_ms: u64,

    /// Волатильность рынка
    pub volatility: f64,

    /// Логирование
    pub log_level: Option<String>,

    /// Путь к лог-файлу
    pub log_file: Option<String>,
}

/// Конфигурация сервера (внутреннее представление)
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// TCP адрес для привязки
    pub bind_addr: SocketAddr,

    /// UDP адрес для ping сообщений
    pub ping_addr: SocketAddr,

    /// Поддерживаемые тикеры
    pub supported_tickers: Vec<String>,

    /// Таймаут ping в секундах
    pub ping_timeout_secs: u64,

    /// Максимальное количество клиентов
    pub max_clients: usize,

    /// Интервал генерации котировок в миллисекундах
    pub generation_interval_ms: u64,

    /// Волатильность рынка
    pub volatility: f64,

    /// Уровень логирования
    pub log_level: String,

    /// Путь к лог-файлу
    pub log_file: Option<String>,
}

/// Ошибки конфигурации
#[derive(Debug, Error)]
pub enum ConfigValidationError {
    #[error("Неверный адрес: {0}")]
    InvalidAddress(String),
    #[error("Список тикеров пуст")]
    EmptyTickers,
    #[error("Таймаут должен быть больше 0")]
    InvalidTimeout,
    #[error("Интервал генерации должен быть больше 0")]
    InvalidInterval,
    #[error("Волатильность должна быть между 0 и 1")]
    InvalidVolatility,
}

impl ServerConfig {
    /// Создает конфигурацию из настроек
    pub fn from_settings(settings: ServerSettings) -> Self {
        let bind_addr = settings.bind_addr.parse()
            .unwrap_or_else(|_| "127.0.0.1:7878".parse().unwrap());

        let ping_addr = settings.ping_addr.parse()
            .unwrap_or_else(|_| "127.0.0.1:7879".parse().unwrap());

        let supported_tickers = settings.tickers.unwrap_or_else(|| {
            if let Some(file_path) = &settings.ticker_file {
                Self::load_tickers_from_file(file_path).unwrap_or_default()
            } else {
                vec![
                    "AAPL".to_string(),
                    "GOOGL".to_string(),
                    "TSLA".to_string(),
                    "MSFT".to_string(),
                    "AMZN".to_string(),
                ]
            }
        });

        Self {
            bind_addr,
            ping_addr,
            supported_tickers,
            ping_timeout_secs: settings.ping_timeout_secs,
            max_clients: settings.max_clients,
            generation_interval_ms: settings.generation_interval_ms,
            volatility: settings.volatility,
            log_level: settings.log_level.unwrap_or_else(|| "info".to_string()),
            log_file: settings.log_file,
        }
    }

    /// Валидирует конфигурацию
    pub fn validate(&self) -> Result<(), ConfigValidationError> {
        if self.supported_tickers.is_empty() {
            return Err(ConfigValidationError::EmptyTickers);
        }

        if self.ping_timeout_secs == 0 {
            return Err(ConfigValidationError::InvalidTimeout);
        }

        if self.generation_interval_ms == 0 {
            return Err(ConfigValidationError::InvalidInterval);
        }

        if self.volatility <= 0.0 || self.volatility > 1.0 {
            return Err(ConfigValidationError::InvalidVolatility);
        }

        Ok(())
    }

    /// Загружает тикеры из файла
    fn load_tickers_from_file(path: &str) -> Result<Vec<String>, std::io::Error> {
        use std::fs;

        let content = fs::read_to_string(path)?;
        let tickers: Vec<String> = content
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.to_uppercase())
            .collect();

        Ok(tickers)
    }

    /// Создает конфигурацию по умолчанию
    pub fn default() -> Self {
        Self::from_settings(ServerSettings::default())
    }
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            bind_addr: "127.0.0.1:7878".to_string(),
            ping_addr: "127.0.0.1:7879".to_string(),
            ticker_file: None,
            tickers: None,
            ping_timeout_secs: 5,
            max_clients: 100,
            generation_interval_ms: 500,
            volatility: 0.02,
            log_level: Some("info".to_string()),
            log_file: None,
        }
    }
}
