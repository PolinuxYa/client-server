//! Точка входа: парсинг аргументов, загрузка тикеров, запуск сервера, обработка Ctrl+C.

use anyhow::{Context, Result};
use clap::Parser;
use log::{info, warn};
use quote_server::ServerBuilder;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;

#[derive(Debug, Parser)]
#[clap(name = "quote-server", about = "Сервер котировок (std::thread, std::net)")]
struct Opt {
    #[clap(short, long, default_value = "127.0.0.1:7878")]
    bind: std::net::SocketAddr,

    #[clap(long, default_value = "127.0.0.1:7879")]
    ping_addr: std::net::SocketAddr,

    #[clap(short, long, default_value = "configs/tickers.txt")]
    ticker_file: PathBuf,

    #[clap(long, default_value = "5")]
    ping_timeout: u64,

    #[clap(long, default_value = "100")]
    max_clients: usize,

    #[clap(long, default_value = "500")]
    gen_interval: u64,

    #[clap(long, default_value = "0.02")]
    volatility: f64,
}

fn main() -> Result<()> {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();

    let opt = Opt::parse();

    let tickers = read_tickers(&opt.ticker_file).context("файл с тикерами")?;
    if tickers.is_empty() {
        warn!("Нет тикеров в {:?}", opt.ticker_file);
    }

    let server = ServerBuilder::new()
        .bind_addr(opt.bind)
        .ping_addr(opt.ping_addr)
        .supported_tickers(tickers)
        .ping_timeout_secs(opt.ping_timeout)
        .max_clients(opt.max_clients)
        .generation_interval_ms(opt.gen_interval)
        .volatility(opt.volatility)
        .build()
        .context("сборка сервера")?;

    info!("Сервер запущен TCP {} UDP {}", opt.bind, opt.ping_addr);
    info!("Тикеров: {}", server.supported_tickers_count());
    info!("Остановка: Ctrl+C");

    let (shutdown_tx, shutdown_rx) = mpsc::channel();
    ctrlc::set_handler(move || {
        let _ = shutdown_tx.send(());
    })
    .context("Ctrl+C handler")?;

    server.run(shutdown_rx)?;
    info!("Сервер остановлен");
    Ok(())
}

/// Читает тикеры из файла: по одному на строку, пустые и строки с '#' игнорируются.
fn read_tickers(path: &PathBuf) -> Result<Vec<String>> {
    let s = fs::read_to_string(path)?;
    Ok(s.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split_whitespace().next().unwrap_or(l).to_uppercase())
        .filter(|t| t.chars().all(|c| c.is_ascii_alphabetic()))
        .collect())
}
