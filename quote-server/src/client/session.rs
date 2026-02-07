//! Сессия клиента.
//!
//! Содержит информацию о конкретном клиенте:
//! 1. Идентификатор и адреса
//! 2. Подписанные тикеры
//! 3. Время последней активности
//! 4. Статистику подключения

use std::net::SocketAddr;
use chrono::{DateTime, Utc};

/// Сессия клиента
#[derive(Debug, Clone)]
pub struct ClientSession {
    /// Уникальный идентификатор клиента
    id: u64,

    /// TCP адрес клиента
    tcp_addr: SocketAddr,

    /// UDP адрес клиента для получения котировок
    udp_addr: SocketAddr,

    /// Тикеры, на которые подписан клиент
    subscribed_tickers: Vec<String>,

    /// Время последнего ping
    last_ping: DateTime<Utc>,

    /// Время регистрации
    registered_at: DateTime<Utc>,

    /// Количество полученных котировок
    quotes_received: u64,
}

/// Конфигурация клиента
#[derive(Debug, Clone)]
pub struct ClientConfig {
    /// Максимальное количество тикеров на клиента
    pub max_tickers_per_client: usize,

    /// Разрешенные тикеры (если пусто - все разрешены)
    pub allowed_tickers: Vec<String>,
}

impl ClientSession {
    /// Создает новую сессию клиента
    pub fn new(
        id: u64,
        tcp_addr: SocketAddr,
        udp_addr: SocketAddr,
        subscribed_tickers: Vec<String>,
        registration_time: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            tcp_addr,
            udp_addr,
            subscribed_tickers,
            last_ping: registration_time,
            registered_at: registration_time,
            quotes_received: 0,
        }
    }

    /// Возвращает идентификатор клиента
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Возвращает TCP адрес клиента
    pub fn tcp_addr(&self) -> SocketAddr {
        self.tcp_addr
    }

    /// Возвращает UDP адрес клиента
    pub fn udp_addr(&self) -> SocketAddr {
        self.udp_addr
    }

    /// Возвращает подписанные тикеры
    pub fn subscribed_tickers(&self) -> &Vec<String> {
        &self.subscribed_tickers
    }

    /// Проверяет, подписан ли клиент на тикер
    pub fn subscribed_to_ticker(&self, ticker: &str) -> bool {
        self.subscribed_tickers.iter().any(|t| t == ticker)
    }

    /// Возвращает время последнего ping
    pub fn last_ping(&self) -> DateTime<Utc> {
        self.last_ping
    }

    /// Обновляет время последнего ping
    pub fn update_last_ping(&mut self, ping_time: DateTime<Utc>) {
        self.last_ping = ping_time;
    }

    /// Увеличивает счетчик полученных котировок
    pub fn increment_quotes_received(&mut self) {
        self.quotes_received += 1;
    }

    /// Возвращает время регистрации
    pub fn registered_at(&self) -> DateTime<Utc> {
        self.registered_at
    }

    /// Возвращает количество полученных котировок
    pub fn quotes_received(&self) -> u64 {
        self.quotes_received
    }

    /// Возвращает продолжительность сессии
    pub fn session_duration(&self) -> chrono::Duration {
        Utc::now() - self.registered_at
    }
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            max_tickers_per_client: 50,
            allowed_tickers: Vec::new(),
        }
    }
}
