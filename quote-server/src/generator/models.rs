//! Модели данных для генератора котировок.
//!
//! Содержит структуры для:
//! 1. Состояния тикера
//! 2. Профиля тикера
//! 3. Рыночной сессии

/// Состояние одного тикера
#[derive(Debug, Clone)]
pub struct QuoteState {
    /// Текущая цена тикера
    pub current_price: f64,

    /// Профиль тикера (объем, волатильность)
    pub profile: TickerProfile,

    /// Последний объем торгов
    pub last_volume: u32,

    /// Максимальная цена за сессию
    pub high: f64,

    /// Минимальная цена за сессию
    pub low: f64,
}

/// Профиль тикера (характеристики)
#[derive(Debug, Clone)]
pub struct TickerProfile {
    /// Базовый объем торгов
    pub base_volume: u32,

    /// Множитель волатильности
    pub volatility_multiplier: f64,
}

/// Рыночная сессия (время высокой активности)
#[derive(Debug, Clone)]
pub struct MarketSession {
    /// Название сессии
    pub name: String,

    /// Время начала (часы)
    pub start_hour: u8,

    /// Время окончания (часы)
    pub end_hour: u8,

    /// Множитель волатильности
    pub volatility_multiplier: f64,
}

impl MarketSession {
    /// Создает утреннюю сессию
    pub fn morning() -> Self {
        Self {
            name: "Утренняя".to_string(),
            start_hour: 9,
            end_hour: 10,
            volatility_multiplier: 1.5,
        }
    }

    /// Создает вечернюю сессию
    pub fn evening() -> Self {
        Self {
            name: "Вечерняя".to_string(),
            start_hour: 15,
            end_hour: 16,
            volatility_multiplier: 1.3,
        }
    }

    /// Проверяет, активна ли сессия сейчас
    pub fn is_active(&self, hour: u8) -> bool {
        hour >= self.start_hour && hour <= self.end_hour
    }
}
