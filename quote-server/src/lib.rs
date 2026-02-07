//! # Quote Server
//!
//! Многопоточный сервер потоковых котировок акций на базе `std::thread`,
//! `std::sync::mpsc` и `std::net` (TcpListener, TcpStream, UdpSocket).
//!
//! ## Основные компоненты
//!
//! - **[QuoteServer]** — ядро: запуск потоков (генератор, рассылка, TCP, UDP, монитор таймаутов).
//! - **[ServerBuilder]** — конфигурация и сборка сервера.
//! - **[TcpServer]** / **[UdpPingServer]** — приём подключений и PING/PONG.
//! - **[ClientManager]** — регистрация клиентов, рассылка котировок только по подписанным тикерам, Keep-Alive по таймауту PING.
//! - **[QuoteGenerator]** — генерация котировок и отправка в канал.

#![allow(dead_code)]

pub mod client;
pub mod common;
pub mod config;
pub mod configs;
pub mod generator;
pub mod network;
pub mod server;

pub use client::ClientManager;
pub use common::protocol::{Command, StockQuote};
pub use configs::ServerSettings;
pub use generator::QuoteGenerator;
pub use network::{TcpServer, UdpPingServer};
pub use server::{BuilderError, QuoteServer, ServerBuilder, ServerError};

/// Версия из Cargo.toml.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Максимум клиентов по умолчанию.
pub const DEFAULT_MAX_CLIENTS: usize = 100;
/// Таймаут PING по умолчанию (сек).
pub const DEFAULT_PING_TIMEOUT: u64 = 5;
/// Интервал генерации по умолчанию (мс).
pub const DEFAULT_GEN_INTERVAL: u64 = 500;
/// Волатильность по умолчанию (0.02 = 2%).
pub const DEFAULT_VOLATILITY: f64 = 0.02;
