//! Загрузчик конфигурации сервера.
//!
//! Отвечает за:
//! 1. Загрузку конфигурации из TOML файлов
//! 2. Слияние конфигурации из разных источников
//! 3. Валидацию загруженной конфигурации
//! 4. Предоставление конфигурации в удобном формате

use crate::configs::settings::{ServerConfig, ServerSettings};
use std::path::Path;
use thiserror::Error;
use config::{Config, ConfigError as ConfigLibError, Environment, File};

/// Ошибки загрузки конфигурации
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Не удалось загрузить конфигурацию: {0}")]
    LoadFailed(String),
    #[error("Не удалось проанализировать конфигурацию: {0}")]
    ParseFailed(String),
    #[error("Неверная конфигурация: {0}")]
    InvalidConfig(String),
    #[error("Файл конфигурации не найден: {0}")]
    FileNotFound(String),
    #[error("Ошибка IO: {0}")]
    Io(#[from] std::io::Error),
}

impl From<ConfigLibError> for ConfigError {
    fn from(err: ConfigLibError) -> Self {
        ConfigError::LoadFailed(err.to_string())
    }
}

/// Загрузчик конфигурации
pub struct ConfigLoader {
    config: Config,
}

impl ConfigLoader {
    /// Создает новый загрузчик с значениями по умолчанию
    pub fn new() -> Result<Self, ConfigError> {
        let config = Config::builder()
            .set_default("bind_addr", "127.0.0.1:8083")?
            .set_default("ping_addr", "127.0.0.1:8084")?
            .set_default("ping_timeout_secs", 5)?
            .set_default("max_clients", 100)?
            .set_default("generation_interval_ms", 500)?
            .set_default("volatility", 0.02)?
            .set_default("log_level", "info")?
            .build()?;

        Ok(Self { config })
    }

    /// Загружает конфигурацию из файла (если файл существует)
    pub fn load_file<P: AsRef<Path>>(&mut self, path: P) -> Result<(), ConfigError> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(ConfigError::FileNotFound(path.to_string_lossy().to_string()));
        }

        let new_config = Config::builder()
            .add_source(self.config.clone())
            .add_source(File::from(path))
            .build()?;

        self.config = new_config;
        Ok(())
    }

    /// Загружает конфигурацию из переменных окружения
    pub fn load_env(&mut self, prefix: &str) -> Result<(), ConfigError> {
        let new_config = Config::builder()
            .add_source(self.config.clone())
            .add_source(Environment::with_prefix(prefix).separator("_"))
            .build()?;

        self.config = new_config;
        Ok(())
    }

    /// Собирает конфигурацию
    pub fn build(self) -> Result<ServerConfig, ConfigError> {
        let settings: ServerSettings = self
            .config
            .try_deserialize()
            .map_err(|e| ConfigError::ParseFailed(e.to_string()))?;

        let config = ServerConfig::from_settings(settings);

        config
            .validate()
            .map_err(|e| ConfigError::InvalidConfig(e.to_string()))?;

        Ok(config)
    }

    /// Загружает конфигурацию из нескольких источников
    pub fn load() -> Result<ServerConfig, ConfigError> {
        let mut loader = Self::new()?;

        let _ = loader.load_file("configs/default.toml");
        let _ = loader.load_file("config/default.toml");
        let _ = loader.load_file("configs/local.toml");

        let _ = loader.load_env("QUOTE_SERVER");

        loader.build()
    }
}

impl Default for ConfigLoader {
    fn default() -> Self {
        Self::new().expect("Не удалось создать ConfigLoader")
    }
}
