//! Генератор котировок: случайное блуждание цен и отправка в канал.

use crate::common::protocol::StockQuote;
use crate::configs::settings::ServerConfig;
use rand::Rng;
use std::sync::mpsc::Sender;

/// Начальная цена: нижняя граница диапазона.
const INIT_PRICE_BASE: f64 = 100.0;
/// Начальная цена: разброс выше базы (0..RANGE).
const INIT_PRICE_RANGE: f64 = 50.0;
/// Минимальная цена (защита от нуля/отрицательных).
const MIN_PRICE: f64 = 0.01;
/// Коэффициент bid относительно price.
const BID_RATIO: f64 = 0.999;
/// Коэффициент ask относительно price.
const ASK_RATIO: f64 = 1.001;
/// Объём: минимальное значение.
const VOLUME_MIN: u32 = 1000;
/// Объём: максимальное значение (не включительно).
const VOLUME_MAX: u32 = 1_000_000;

/// Генерирует котировки по списку тикеров и шлёт их в `quote_tx`.
pub struct QuoteGenerator {
    config: ServerConfig,
    quote_tx: Sender<StockQuote>,
    ticker_states: std::collections::HashMap<String, f64>,
}

impl QuoteGenerator {
    /// Инициализирует цены для каждого тикера из конфига (базовое значение 100–150).
    pub fn new(config: ServerConfig, quote_tx: Sender<StockQuote>) -> Self {
        let mut ticker_states = std::collections::HashMap::new();
        let mut rng = rand::thread_rng();
        for ticker in &config.supported_tickers {
            ticker_states.insert(
                ticker.clone(),
                INIT_PRICE_BASE + rng.gen_range(0.0..INIT_PRICE_RANGE),
            );
        }
        Self {
            config,
            quote_tx,
            ticker_states,
        }
    }

    /// Один проход: обновляет цену каждого тикера (волатильность из конфига), формирует `StockQuote` и отправляет в канал.
    pub fn generate_batch(&mut self) {
        let mut rng = rand::thread_rng();
        for (ticker, price) in self.ticker_states.iter_mut() {
            let change = rng.gen_range(-self.config.volatility..self.config.volatility);
            *price = (*price * (1.0 + change)).max(MIN_PRICE);
            let quote = StockQuote {
                ticker: ticker.clone(),
                price: *price,
                bid: Some(*price * BID_RATIO),
                ask: Some(*price * ASK_RATIO),
                volume: rng.gen_range(VOLUME_MIN..VOLUME_MAX),
                timestamp: chrono::Utc::now().timestamp_millis() as u64,
                change: Some(change),
                change_percent: Some(change * 100.0),
            };
            let _ = self.quote_tx.send(quote);
        }
    }
}
