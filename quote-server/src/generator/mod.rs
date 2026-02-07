//! Генератор котировок акций.
//!
//! Отвечает за:
//! 1. Генерацию цен по тикерам
//! 2. Учет волатильности и сессий
//! 3. Рассылку котировок в канал

mod config;
mod engine;
mod models;

pub use config::GeneratorConfig;
pub use engine::QuoteGenerator;
pub use models::{MarketSession, QuoteState, TickerProfile};
