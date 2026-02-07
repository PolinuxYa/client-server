//! Конфигурация сервера.
//!
//! Этот модуль отвечает за:
//! 1. Загрузку конфигурации из файлов
//! 2. Парсинг конфигурации
//! 3. Валидацию настроек
//! 4. Предоставление конфигурации компонентам

pub mod loader;
pub mod settings;

pub use loader::{ConfigLoader, ConfigError};
pub use settings::{ServerConfig, ServerSettings};
