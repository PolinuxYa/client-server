//! Поток периодической отправки PING на UDP-адрес сервера (Keep-Alive).

use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// Интервал отправки PING (мс).
const PING_INTERVAL_MS: u64 = 2000;
/// Шаг проверки shutdown внутри интервала (мс).
const PING_POLL_SLEEP_MS: u64 = 100;

/// В цикле раз в `PING_INTERVAL_MS` отправляет "PING" на `ping_addr` до срабатывания `shutdown`.
/// При невалидном адресе или ошибке сокета логирует и выходит.
pub fn run_ping_thread(ping_addr: &str, shutdown: Arc<AtomicBool>) {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => {
            eprintln!("PING: не удалось создать сокет: {}", e);
            return;
        }
    };
    let target: std::net::SocketAddr = match ping_addr.parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("PING: неверный адрес {}: {}", ping_addr, e);
            return;
        }
    };

    let steps = (PING_INTERVAL_MS / PING_POLL_SLEEP_MS).max(1) as usize;
    while !shutdown.load(Ordering::Relaxed) {
        let _ = socket.send_to(b"PING", target);
        for _ in 0..steps {
            if shutdown.load(Ordering::Relaxed) {
                return;
            }
            thread::sleep(Duration::from_millis(PING_POLL_SLEEP_MS));
        }
    }
}
