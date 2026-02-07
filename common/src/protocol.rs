//! Типы протокола: котировки, команды, ошибки.

use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use thiserror::Error;

/// Котировка акции
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockQuote {
    pub ticker: String,
    pub price: f64,
    pub bid: Option<f64>,
    pub ask: Option<f64>,
    pub volume: u32,
    pub timestamp: u64,
    pub change: Option<f64>,
    pub change_percent: Option<f64>,
}

/// Команда от клиента к серверу
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Подписка на стрим котировок по UDP
    Stream {
        udp_addr: SocketAddr,
        tickers: Vec<String>,
    },
    /// Проверка соединения
    Ping,
    /// Остановить стрим
    Stop,
    /// Список поддерживаемых тикеров
    List,
    /// Справка по командам
    Help,
    /// Ответ на ping (от сервера к клиенту)
    Pong,
}

/// Ошибки протокола
#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("Неверный формат: {0}")]
    InvalidFormat(String),
    #[error("Неизвестная команда: {0}")]
    UnknownCommand(String),
}

impl Command {
    /// Парсит строку команды от клиента
    pub fn parse(
        input: &str,
        supported_tickers: &[String],
    ) -> Result<Self, ProtocolError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(ProtocolError::InvalidFormat("Пустая команда".into()));
        }

        let parts: Vec<&str> = input.split_whitespace().collect();
        let cmd = parts.first().map(|s| s.to_uppercase()).unwrap_or_default();

        match cmd.as_str() {
            "STREAM" => {
                if parts.len() < 3 {
                    return Err(ProtocolError::InvalidFormat(
                        "STREAM требует: STREAM <udp-адрес> <тикер1> [тикер2...]".into(),
                    ));
                }
                let udp_addr: SocketAddr = parts[1]
                    .parse()
                    .map_err(|_| ProtocolError::InvalidFormat("Неверный UDP адрес".into()))?;
                let tickers: Vec<String> = parts[2..]
                    .iter()
                    .map(|s| s.to_uppercase())
                    .filter(|t| supported_tickers.contains(t))
                    .map(String::from)
                    .collect();
                if tickers.is_empty() {
                    return Err(ProtocolError::InvalidFormat(
                        "Нет допустимых тикеров из списка поддерживаемых".into(),
                    ));
                }
                Ok(Command::Stream { udp_addr, tickers })
            }
            "PING" => Ok(Command::Ping),
            "STOP" | "BYE" => Ok(Command::Stop),
            "LIST" => Ok(Command::List),
            "HELP" => Ok(Command::Help),
            "PONG" => Ok(Command::Pong),
            _ => Err(ProtocolError::UnknownCommand(input.to_string())),
        }
    }
}
