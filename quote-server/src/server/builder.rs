//! Fluent builder для конфигурации и сборки сервера.

use crate::configs::settings::ServerConfig;
use std::net::SocketAddr;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BuilderError {
    #[error("Отсутствует обязательное поле: {0}")]
    MissingField(String),
    #[error("Неверная конфигурация: {0}")]
    InvalidConfig(String),
}

/// Пошаговая настройка сервера с валидацией при `build()`.
pub struct ServerBuilder {
    config: ServerConfig,
}

impl ServerBuilder {
    pub fn new() -> Self {
        Self {
            config: ServerConfig::default(),
        }
    }

    pub fn bind_addr(mut self, addr: SocketAddr) -> Self {
        self.config.bind_addr = addr;
        self
    }

    pub fn ping_addr(mut self, addr: SocketAddr) -> Self {
        self.config.ping_addr = addr;
        self
    }

    pub fn supported_tickers(mut self, tickers: Vec<String>) -> Self {
        self.config.supported_tickers = tickers;
        self
    }

    pub fn ping_timeout_secs(mut self, timeout: u64) -> Self {
        self.config.ping_timeout_secs = timeout;
        self
    }

    pub fn max_clients(mut self, max: usize) -> Self {
        self.config.max_clients = max;
        self
    }

    pub fn generation_interval_ms(mut self, interval: u64) -> Self {
        self.config.generation_interval_ms = interval;
        self
    }

    pub fn volatility(mut self, volatility: f64) -> Self {
        self.config.volatility = volatility.max(0.0).min(1.0);
        self
    }

    /// Собирает сервер; возвращает ошибку при невалидной конфигурации.
    pub fn build(self) -> Result<crate::QuoteServer, BuilderError> {
        if self.config.supported_tickers.is_empty() {
            return Err(BuilderError::MissingField("supported_tickers".to_string()));
        }
        if self.config.ping_timeout_secs == 0 {
            return Err(BuilderError::InvalidConfig("ping_timeout_secs > 0".to_string()));
        }
        if self.config.generation_interval_ms == 0 {
            return Err(BuilderError::InvalidConfig("generation_interval_ms > 0".to_string()));
        }
        crate::QuoteServer::new(self.config)
            .map_err(|e| BuilderError::InvalidConfig(e.to_string()))
    }
}

impl Default for ServerBuilder {
    fn default() -> Self {
        Self::new()
    }
}
