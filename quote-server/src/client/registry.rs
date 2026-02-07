//! Реестр клиентов с расширенными возможностями поиска.
//!
//! Позволяет искать клиентов по различным критериям:
//! 1. По ID
//! 2. По адресу
//! 3. По подписанным тикерам
//! 4. По активности

use super::session::ClientSession;
use std::net::SocketAddr;
use std::collections::HashMap;
use chrono::{DateTime, Utc};

/// Реестр клиентов
pub struct ClientRegistry {
    by_id: HashMap<u64, ClientSession>,
    by_tcp_addr: HashMap<SocketAddr, u64>,
    by_udp_addr: HashMap<SocketAddr, u64>,
    by_ticker: HashMap<String, Vec<u64>>,
    last_activity: HashMap<u64, DateTime<Utc>>,
}

impl ClientRegistry {
    /// Создает новый реестр
    pub fn new() -> Self {
        Self {
            by_id: HashMap::new(),
            by_tcp_addr: HashMap::new(),
            by_udp_addr: HashMap::new(),
            by_ticker: HashMap::new(),
            last_activity: HashMap::new(),
        }
    }

    /// Регистрирует клиента в реестре
    pub fn register(&mut self, client: ClientSession) {
        let client_id = client.id();
        let tcp_addr = client.tcp_addr();
        let udp_addr = client.udp_addr();
        let tickers = client.subscribed_tickers().clone();

        self.by_id.insert(client_id, client);
        self.by_tcp_addr.insert(tcp_addr, client_id);
        self.by_udp_addr.insert(udp_addr, client_id);

        for ticker in tickers {
            self.by_ticker
                .entry(ticker)
                .or_insert_with(Vec::new)
                .push(client_id);
        }

        self.last_activity.insert(client_id, Utc::now());
    }

    /// Удаляет клиента из реестра
    pub fn unregister(&mut self, client_id: u64) -> Option<ClientSession> {
        if let Some(client) = self.by_id.remove(&client_id) {
            self.by_tcp_addr.remove(&client.tcp_addr());
            self.by_udp_addr.remove(&client.udp_addr());

            for ticker in client.subscribed_tickers() {
                if let Some(clients) = self.by_ticker.get_mut(ticker) {
                    clients.retain(|&id| id != client_id);
                    if clients.is_empty() {
                        self.by_ticker.remove(ticker);
                    }
                }
            }

            self.last_activity.remove(&client_id);
            Some(client)
        } else {
            None
        }
    }

    /// Ищет клиента по ID
    pub fn find_by_id(&self, client_id: u64) -> Option<&ClientSession> {
        self.by_id.get(&client_id)
    }

    /// Ищет клиента по TCP адресу
    pub fn find_by_tcp_addr(&self, addr: SocketAddr) -> Option<&ClientSession> {
        self.by_tcp_addr.get(&addr).and_then(|id| self.by_id.get(id))
    }

    /// Ищет клиента по UDP адресу
    pub fn find_by_udp_addr(&self, addr: SocketAddr) -> Option<&ClientSession> {
        self.by_udp_addr.get(&addr).and_then(|id| self.by_id.get(id))
    }

    /// Ищет клиентов, подписанных на тикер
    pub fn find_by_ticker(&self, ticker: &str) -> Vec<&ClientSession> {
        self.by_ticker
            .get(ticker)
            .map(|ids| ids.iter().filter_map(|id| self.by_id.get(id)).collect())
            .unwrap_or_default()
    }

    /// Обновляет время последней активности
    pub fn update_activity(&mut self, client_id: u64) {
        self.last_activity.insert(client_id, Utc::now());
    }

    /// Возвращает неактивных клиентов (давно не было активности)
    pub fn find_inactive(&self, timeout_seconds: u64) -> Vec<u64> {
        let now = Utc::now();
        self.last_activity
            .iter()
            .filter_map(|(&id, &last_active)| {
                let seconds_inactive = now.signed_duration_since(last_active).num_seconds();
                if seconds_inactive > timeout_seconds as i64 {
                    Some(id)
                } else {
                    None
                }
            })
            .collect()
    }

    /// Возвращает всех клиентов
    pub fn all_clients(&self) -> Vec<&ClientSession> {
        self.by_id.values().collect()
    }

    /// Возвращает количество клиентов
    pub fn count(&self) -> usize {
        self.by_id.len()
    }
}

impl Default for ClientRegistry {
    fn default() -> Self {
        Self::new()
    }
}
