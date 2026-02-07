//! Аргументы командной строки (clap).

use clap::Parser;

/// Параметры запуска клиента котировок.
#[derive(Parser, Debug)]
#[command(name = "quote-client", about = "Клиент подписки на поток котировок")]
pub struct Args {
    /// Адрес и порт TCP-сервера (например 127.0.0.1:7878)
    #[arg(short, long, default_value = "127.0.0.1:7878")]
    pub server: String,

    /// Адрес и порт для приёма UDP-данных (сюда приходят котировки; указывается в STREAM)
    #[arg(short, long, default_value = "127.0.0.1:9000")]
    pub udp: String,

    /// Адрес и порт UDP сервера для отправки PING (например 127.0.0.1:7879)
    #[arg(short, long, default_value = "127.0.0.1:7879")]
    pub ping_addr: String,

    /// Путь к файлу со списком тикеров (по одному на строку)
    #[arg(short, long, value_name = "FILE")]
    pub tickers: String,
}
