//! Точка входа: парсинг аргументов, подписка по TCP, приём UDP, поток PING, обработка Ctrl+C.
//!
//! Порядок завершения: Ctrl+C выставляет флаг → `receive_loop` выходит по таймауту чтения →
//! затем join потока PING (он тоже проверяет флаг). Deadlock нет: каналы не используются.

use clap::Parser;
use client::{load_tickers, receive_loop, run_ping_thread, send_stream_command, Args};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let tickers = load_tickers(&args.tickers)?;
    if tickers.is_empty() {
        return Err("Список тикеров пуст".into());
    }
    println!("Тикеры из {}: {:?}", args.tickers, tickers);

    send_stream_command(&args.server, &args.udp, &tickers)?;

    let shutdown = Arc::new(AtomicBool::new(false));
    let shutdown_ctrlc = Arc::clone(&shutdown);
    ctrlc::set_handler(move || {
        shutdown_ctrlc.store(true, Ordering::Relaxed);
    })?;

    let ping_addr = args.ping_addr.clone();
    let shutdown_ping = Arc::clone(&shutdown);
    let ping_handle = thread::spawn(move || run_ping_thread(&ping_addr, shutdown_ping));

    receive_loop(&args.udp, shutdown.as_ref())?;

    shutdown.store(true, Ordering::Relaxed);
    let _ = ping_handle.join();
    println!("Завершение.");
    Ok(())
}
