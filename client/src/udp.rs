//! Приём UDP-датаграмм с котировками и вывод в консоль.
//! Невалидный JSON (не котировка) выводится как сырое сообщение; ошибки чтения логируются.

use quote_common::protocol::StockQuote;
use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Таймаут чтения UDP (мс), чтобы цикл мог проверять `shutdown`.
const UDP_READ_TIMEOUT_MS: u64 = 500;
/// Размер буфера приёма (достаточно для JSON котировки).
const UDP_RECV_BUF_SIZE: usize = 4096;

/// Привязывает сокет к `addr`, выставляет таймаут чтения и в цикле принимает данные до `shutdown`.
/// Котировки (JSON) печатает в консоль; прочие сообщения (например PONG) игнорирует или выводит как есть.
pub fn receive_loop(
    addr: &str,
    shutdown: &AtomicBool,
) -> Result<(), Box<dyn std::error::Error>> {
    let socket = UdpSocket::bind(addr)?;
    socket
        .set_read_timeout(Some(Duration::from_millis(UDP_READ_TIMEOUT_MS)))
        .ok();
    println!("Приём котировок на UDP {} (Ctrl+C — выход)", addr);

    let mut buf = [0u8; UDP_RECV_BUF_SIZE];
    while !shutdown.load(Ordering::Relaxed) {
        match socket.recv_from(&mut buf) {
            Ok((len, from)) => {
                if let Ok(s) = std::str::from_utf8(&buf[..len]) {
                    if let Ok(quote) = serde_json::from_str::<StockQuote>(s) {
                        println!(
                            "[{}] {} price={:.2} vol={} change={:.2}%",
                            from,
                            quote.ticker,
                            quote.price,
                            quote.volume,
                            quote.change_percent.unwrap_or(0.0)
                        );
                    } else if s.trim() != "PONG" {
                        println!("UDP от {}: {}", from, s);
                    }
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => {}
            Err(e) => {
                eprintln!("UDP recv: {}", e);
                break;
            }
        }
    }
    Ok(())
}
