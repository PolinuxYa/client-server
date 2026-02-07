//! Общие структуры протокола для клиента и сервера

use serde::{Deserialize, Serialize};
use thiserror::Error;
use std::net::SocketAddr;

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

/// Команды от клиента
#[derive(Debug, Clone)]
pub enum Command {
    Stream {
        udp_addr: SocketAddr,
        tickers: Vec<String>,
    },
    Ping,
    Stop,
    List,
    Help,
    Pong,
}

/// Ошибки протокола
#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("Неверный формат команды: {0}")]
    InvalidFormat(String),
    #[error("Неизвестная команда: {0}")]
    UnknownCommand(String),
    #[error("Неверный адрес: {0}")]
    InvalidAddress(String),
    #[error("Неверные тикеры: {0}")]
    InvalidTickers(String),
}

impl Command {
    /// Парсит строку команды
    pub fn parse(cmd: &str, supported_tickers: &[String]) -> Result<Self, ProtocolError> {
        let parts: Vec<&str> = cmd.split_whitespace().collect();

        if parts.is_empty() {
            return Err(ProtocolError::InvalidFormat("Пустая команда".to_string()));
        }

        match parts[0].to_uppercase().as_str() {
            "STREAM" => {
                if parts.len() < 3 {
                    return Err(ProtocolError::InvalidFormat(
                        "Команда STREAM требует адрес и тикеры".to_string()
                    ));
                }

                let udp_addr: std::net::SocketAddr = parts[1].parse()
                                    .map_err(|e: std::net::AddrParseError| ProtocolError::InvalidAddress(e.to_string()))?;
                let tickers: Vec<String> = parts[2..]
                    .iter()
                    .map(|s| s.to_uppercase())
                    .collect();

                for ticker in &tickers {
                    if !supported_tickers.contains(ticker) {
                        return Err(ProtocolError::InvalidTickers(
                            format!("Тикер {} не поддерживается", ticker)
                        ));
                    }
                }

                Ok(Command::Stream { udp_addr, tickers })
            }

            "PING" => Ok(Command::Ping),
            "STOP" => Ok(Command::Stop),
            "LIST" => Ok(Command::List),
            "HELP" => Ok(Command::Help),
            "PONG" => Ok(Command::Pong),

            _ => Err(ProtocolError::UnknownCommand(parts[0].to_string())),
        }
    }
}
