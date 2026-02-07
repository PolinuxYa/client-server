//! Менеджер клиентов: регистрация, рассылка котировок по UDP, таймауты.

use crate::client::ClientSession;
use crate::common::protocol::StockQuote;
use crate::config::ServerConfig;
use chrono::{DateTime, Utc};
use dashmap::DashMap;
use log::{debug, info, warn};
use parking_lot::RwLock;
use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;

/// Хранит сессии и UDP‑сокеты; рассылает котировки подписанным клиентам.
pub struct ClientManager {
    config: ServerConfig,
    clients: DashMap<u64, ClientSession>,
    next_client_id: Arc<RwLock<u64>>,
    udp_sockets: DashMap<u64, Arc<UdpSocket>>,
}

impl ClientManager {
    pub fn new(config: ServerConfig) -> Self {
        Self {
            config,
            clients: DashMap::new(),
            next_client_id: Arc::new(RwLock::new(1)),
            udp_sockets: DashMap::new(),
        }
    }

    /// Регистрирует клиента по TCP/UDP адресам и списку тикеров; возвращает ID.
    pub fn register_client(
        &self,
        tcp_addr: SocketAddr,
        udp_addr: SocketAddr,
        tickers: Vec<String>,
    ) -> Result<u64, crate::client::error::ClientRegistrationError> {
        let client_id = {
            let mut next_id = self.next_client_id.write();
            let id = *next_id;
            *next_id += 1;
            id
        };

        let udp_socket = UdpSocket::bind("0.0.0.0:0")
            .map_err(|e| crate::client::error::ClientRegistrationError::SocketCreation(e.to_string()))?;
        udp_socket
            .set_nonblocking(true)
            .map_err(|e| crate::client::error::ClientRegistrationError::SocketCreation(e.to_string()))?;

        let session = ClientSession::new(client_id, tcp_addr, udp_addr, tickers, Utc::now());

        self.clients.insert(client_id, session);
        self.udp_sockets.insert(client_id, Arc::new(udp_socket));

        info!("Зарегистрирован клиент {} (TCP: {}, UDP: {})", client_id, tcp_addr, udp_addr);

        Ok(client_id)
    }

    /// Удаляет клиента и его UDP‑сокет.
    pub fn remove_client(&self, client_id: u64) -> bool {
        self.clients.remove(&client_id);
        self.udp_sockets.remove(&client_id);
        info!("Удален клиент {}", client_id);
        true
    }

    /// Отправляет одну котировку клиенту по UDP (JSON), если он подписан на тикер.
    pub fn send_quote_to_client(&self, client_id: u64, quote: &StockQuote) -> Result<(), String> {
        let client = match self.clients.get(&client_id) {
            Some(c) => c,
            None => return Err(format!("Клиент {} не найден", client_id)),
        };
        if !client.subscribed_to_ticker(&quote.ticker) {
            return Ok(());
        }
        let udp_socket = match self.udp_sockets.get(&client_id) {
            Some(s) => s.clone(),
            None => return Err(format!("UDP сокет для клиента {} не найден", client_id)),
        };
        let json = serde_json::to_string(quote).map_err(|e| format!("Сериализация: {}", e))?;
        udp_socket
            .send_to(json.as_bytes(), client.udp_addr())
            .map_err(|e| format!("Отправка: {}", e))?;
        Ok(())
    }

    /// Рассылает котировку всем клиентам, подписанным на данный тикер.
    pub fn broadcast_quote(&self, quote: &StockQuote) {
        for entry in self.clients.iter() {
            let client_id = *entry.key();
            let client = entry.value();
            if client.subscribed_to_ticker(&quote.ticker) {
                if let Err(e) = self.send_quote_to_client(client_id, quote) {
                    warn!("Не удалось отправить котировку клиенту {}: {}", client_id, e);
                }
            }
        }
    }

    /// Обновляет время последнего ping по ID клиента.
    pub fn update_client_ping_time(&self, client_id: u64, ping_time: DateTime<Utc>) -> bool {
        match self.clients.get_mut(&client_id) {
            Some(mut client) => {
                client.update_last_ping(ping_time);
                debug!("Обновлен ping для клиента {}", client_id);
                true
            }
            None => false,
        }
    }

    /// Обновляет время последнего ping по UDP‑адресу (вызывается при приёме PING).
    pub fn update_ping_time_by_udp_addr(&self, udp_addr: SocketAddr, ping_time: DateTime<Utc>) {
        for entry in self.clients.iter() {
            if entry.value().udp_addr() == udp_addr {
                let id = *entry.key();
                drop(entry);
                if let Some(mut c) = self.clients.get_mut(&id) {
                    c.update_last_ping(ping_time);
                }
                return;
            }
        }
    }

    /// Список ID клиентов, у которых последний ping старше `timeout_seconds` секунд.
    pub fn check_client_timeouts(&self, timeout_seconds: u64) -> Vec<u64> {
        let mut timed_out = Vec::new();
        let now = Utc::now();
        for entry in self.clients.iter() {
            let client_id = *entry.key();
            let client = entry.value();
            let secs = now.signed_duration_since(client.last_ping()).num_seconds();
            if secs > timeout_seconds as i64 {
                warn!("Клиент {} таймаут (ping {} с назад)", client_id, secs);
                timed_out.push(client_id);
            }
        }
        timed_out
    }

    pub fn connected_clients(&self) -> usize {
        self.clients.len()
    }

    /// Список поддерживаемых тикеров из конфигурации.
    pub fn supported_tickers(&self) -> Vec<String> {
        self.config.supported_tickers.clone()
    }

    pub fn list_clients(&self) -> Vec<(u64, SocketAddr, Vec<String>)> {
        self.clients
            .iter()
            .map(|entry| {
                let c = entry.value();
                (c.id(), c.tcp_addr(), c.subscribed_tickers().clone())
            })
            .collect()
    }
}
