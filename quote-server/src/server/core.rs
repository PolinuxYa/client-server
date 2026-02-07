//! Ядро сервера: запуск потоков (генератор, рассылка котировок, TCP, UDP, монитор таймаутов).
//!
//! Порядок остановки: сначала сигнал по каналу, затем `is_running = false`; потоки выходят
//! по таймауту/флагу; генератор дропает `quote_tx` → поток рассылки получает Disconnected.
//! Deadlock не возникает: Mutex держится только на время одной операции.

use crate::client::ClientManager;
use crate::common::protocol::StockQuote;
use crate::configs::settings::ServerConfig;
use crate::generator::QuoteGenerator;
use crate::network::{TcpServer, UdpPingServer};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Таймаут приёма котировки из канала (мс); позволяет потоку рассылки реагировать на shutdown.
const RECV_QUOTE_TIMEOUT_MS: u64 = 200;
/// Интервал проверки таймаутов клиентов (сек).
const MONITOR_SLEEP_SECS: u64 = 1;

/// Сервер котировок: владеет потоками и ждёт сигнал остановки по каналу.
pub struct QuoteServer {
    config: ServerConfig,
    client_manager: Arc<Mutex<ClientManager>>,
    join_handles: Vec<thread::JoinHandle<()>>,
    is_running: Arc<AtomicBool>,
}

impl QuoteServer {
    /// Создаёт сервер, запускает все потоки. Конфигурация должна быть валидной.
    pub fn new(config: ServerConfig) -> Result<Self, crate::server::ServerError> {
        config
            .validate()
            .map_err(|e| crate::server::ServerError::Initialization(e.to_string()))?;

        let client_manager = Arc::new(Mutex::new(ClientManager::new(config.clone())));
        let is_running = Arc::new(AtomicBool::new(true));
        let (quote_tx, quote_rx) = mpsc::channel::<StockQuote>();

        let client_mgr = Arc::clone(&client_manager);
        let running = Arc::clone(&is_running);
        let j_quote = thread::spawn(move || {
            while running.load(Ordering::Relaxed) {
                match quote_rx.recv_timeout(Duration::from_millis(RECV_QUOTE_TIMEOUT_MS)) {
                    Ok(quote) => {
                        if let Ok(mgr) = client_mgr.lock() {
                            mgr.broadcast_quote(&quote);
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        let config_gen = config.clone();
        let running_gen = Arc::clone(&is_running);
        let interval_ms = config.generation_interval_ms;
        let j_gen = thread::spawn(move || {
            let mut gen = QuoteGenerator::new(config_gen, quote_tx);
            while running_gen.load(Ordering::Relaxed) {
                gen.generate_batch();
                thread::sleep(Duration::from_millis(interval_ms));
            }
        });

        let config_tcp = config.clone();
        let client_tcp = Arc::clone(&client_manager);
        let run_tcp = Arc::clone(&is_running);
        let j_tcp = thread::spawn(move || {
            let tcp = TcpServer::new(&config_tcp, client_tcp);
            while run_tcp.load(Ordering::Relaxed) {
                tcp.accept_one();
            }
        });

        let config_udp = config.clone();
        let client_udp = Arc::clone(&client_manager);
        let run_udp = Arc::clone(&is_running);
        let j_udp = thread::spawn(move || {
            if let Ok(udp) = UdpPingServer::new(&config_udp, client_udp) {
                udp.run(run_udp);
            }
        });

        let client_mon = Arc::clone(&client_manager);
        let run_mon = Arc::clone(&is_running);
        let timeout_secs = config.ping_timeout_secs;
        let j_mon = thread::spawn(move || {
            while run_mon.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_secs(MONITOR_SLEEP_SECS));
                let to_remove: Vec<u64> = {
                    if let Ok(mgr) = client_mon.lock() {
                        mgr.check_client_timeouts(timeout_secs)
                    } else {
                        vec![]
                    }
                };
                for id in to_remove {
                    if let Ok(m) = client_mon.lock() {
                        m.remove_client(id);
                    }
                }
            }
        });

        Ok(Self {
            config,
            client_manager,
            join_handles: vec![j_quote, j_gen, j_tcp, j_udp, j_mon],
            is_running,
        })
    }

    /// Блокируется до получения сигнала по `shutdown_rx`, затем останавливает все потоки.
    pub fn run(mut self, shutdown_rx: mpsc::Receiver<()>) -> Result<(), crate::server::ServerError> {
        let _ = shutdown_rx.recv();
        self.is_running.store(false, Ordering::Relaxed);
        for h in self.join_handles.drain(..) {
            let _ = h.join();
        }
        Ok(())
    }

    /// Количество поддерживаемых тикеров из конфигурации.
    pub fn supported_tickers_count(&self) -> usize {
        self.config.supported_tickers.len()
    }
}
