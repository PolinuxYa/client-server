//! Обработчики команд (синхронные). Основная логика в tcp_server::process_command.

use crate::client::ClientManager;
use crate::common::protocol::{ProtocolError, StockQuote};
use std::sync::{Arc, Mutex};

pub struct ConnectionHandler;
pub struct CommandProcessor;

impl CommandProcessor {
    /// Синхронная обработка команды (для совместимости; реальная логика в TcpServer::process_command).
    pub fn process(
        _command_str: &str,
        _client_addr: std::net::SocketAddr,
        _client_manager: &Arc<Mutex<ClientManager>>,
        _quote_tx: &std::sync::mpsc::Sender<StockQuote>,
    ) -> Result<String, ProtocolError> {
        Err(ProtocolError::InvalidFormat("используйте TcpServer::process_command".to_string()))
    }
}

impl ConnectionHandler {
    pub fn new() -> Self {
        Self
    }
}
