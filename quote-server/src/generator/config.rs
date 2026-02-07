//! Конфигурация генератора котировок.
//!
//! Содержит настройки для:
//! 1. Интервалов генерации
//! 2. Волатильности
//! 3. Начальных цен
//! 4. Профилей тикеров

use serde::{Serialize, Deserialize};

/// Конфигурация генератора
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratorConfig {
    /// Интервал генерации котировок в миллисекундах
    pub generation_interval_ms: u64,

    /// Базовая волатильность рынка (0.01 = 1%)
    pub base_volatility: f64,

    /// Спред между bid и ask (0.001 = 0.1%)
    pub spread_percentage: f64,

    /// Умножение волатильности в утренние часы
    pub morning_volatility_multiplier: f64,

    /// Умножение волатильности в вечерние часы
    pub evening_volatility_multiplier: f64,

    /// Время начала утренней сессии (часы)
    pub morning_session_start: u8,

    /// Время окончания утренней сессии (часы)
    pub morning_session_end: u8,

    /// Время начала вечерней сессии (часы)
    pub evening_session_start: u8,

    /// Время окончания вечерней сессии (часы)
    pub evening_session_end: u8,
}

impl Default for GeneratorConfig {
    fn default() -> Self {
        Self {
            generation_interval_ms: 500,
            base_volatility: 0.02,
            spread_percentage: 0.001,
            morning_volatility_multiplier: 1.5,
            evening_volatility_multiplier: 1.3,
            morning_session_start: 9,
            morning_session_end: 10,
            evening_session_start: 15,
            evening_session_end: 16,
        }
    }
}
