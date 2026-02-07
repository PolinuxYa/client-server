//! UDP‑сервер для приёма PING и отправки PONG; обновление времени последней активности клиента (Keep-Alive).

use crate::client::ClientManager;
use crate::configs::settings::ServerConfig;
use chrono::Utc;
use log::{debug, error, info};
use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Размер буфера для приёма UDP (достаточно для "PING").
const UDP_PING_BUF_SIZE: usize = 1024;
/// Пауза при WouldBlock в цикле приёма (мс).
const UDP_POLL_SLEEP_MS: u64 = 10;

/// Слушает `config.ping_addr`, на "PING" отвечает "PONG" и обновляет `last_ping` у клиента.
pub struct UdpPingServer {
    socket: UdpSocket,
    client_manager: Arc<Mutex<ClientManager>>,
}

impl UdpPingServer {
    /// Привязывает UDP сокет к `config.ping_addr` (non-blocking).
    pub fn new(
        config: &ServerConfig,
        client_manager: Arc<Mutex<ClientManager>>,
    ) -> Result<Self, std::io::Error> {
        let socket = UdpSocket::bind(config.ping_addr)?;
        socket.set_nonblocking(true)?;
        info!("UDP ping сервер привязан к {}", config.ping_addr);
        Ok(Self {
            socket,
            client_manager,
        })
    }

    /// Цикл приёма до тех пор, пока `is_running` истинно.
    pub fn run(&self, is_running: Arc<AtomicBool>) {
        let mut buf = [0u8; UDP_PING_BUF_SIZE];
        while is_running.load(Ordering::Relaxed) {
            match self.socket.recv_from(&mut buf) {
                Ok((len, src)) => {
                    if let Ok(s) = std::str::from_utf8(&buf[..len]) {
                        if s.trim() == "PING" {
                            debug!("PING от {}", src);
                            let _ = self.socket.send_to(b"PONG", src);
                            if let Ok(mgr) = self.client_manager.lock() {
                                mgr.update_ping_time_by_udp_addr(src, Utc::now());
                            }
                        }
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(UDP_POLL_SLEEP_MS));
                }
                Err(e) => {
                    error!("UDP recv: {}", e);
                }
            }
        }
    }
}
