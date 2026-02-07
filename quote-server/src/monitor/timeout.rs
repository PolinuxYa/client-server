//! Мониторинг таймаутов клиентов.
//!
//! Отвечает за:
//! 1. Регулярную проверку активности клиентов
//! 2. Удаление неактивных клиентов
//! 3. Логирование таймаутов
//! 4. Обновление метрик

use crate::configs::settings::ServerConfig;
use crate::client::ClientManager;
use crate::monitor::metrics::MetricsCollector;
use tokio::sync::{broadcast, RwLock};
use tokio::time::{Duration, interval};
use std::sync::Arc;
use log::{info, warn};
use chrono::Utc;

/// Монитор таймаутов
pub struct TimeoutMonitor {
    config: ServerConfig,
    client_manager: Arc<RwLock<ClientManager>>,
    metrics_collector: Arc<MetricsCollector>,
    shutdown_rx: broadcast::Receiver<()>,
}

/// Handle для управления монитором таймаутов
pub struct TimeoutMonitorHandle {
    monitor: Arc<TimeoutMonitor>,
    task_handle: Option<tokio::task::JoinHandle<()>>,
}

impl TimeoutMonitor {
    /// Создает новый монитор таймаутов
    pub fn new(
        config: ServerConfig,
        client_manager: Arc<RwLock<ClientManager>>,
        metrics_collector: Arc<MetricsCollector>,
        shutdown_rx: broadcast::Receiver<()>,
    ) -> Self {
        Self {
            config,
            client_manager,
            metrics_collector,
            shutdown_rx,
        }
    }

    /// Запускает монитор таймаутов
    pub fn start(self) -> TimeoutMonitorHandle {
        let monitor = Arc::new(self);
        let monitor_clone = Arc::clone(&monitor);

        let task_handle = tokio::spawn(async move {
            monitor_clone.run().await;
        });

        TimeoutMonitorHandle {
            monitor,
            task_handle: Some(task_handle),
        }
    }

    /// Основной цикл монитора таймаутов
    async fn run(&self) {
        info!("Запуск монитора таймаутов...");

        let mut interval = interval(Duration::from_secs(1));
        let mut shutdown_rx = self.shutdown_rx.resubscribe();

        loop {
            let  shutdown_fut = shutdown_rx.recv();
            tokio::pin!(shutdown_fut);

            tokio::select! {
                _ = interval.tick() => {
                    self.check_timeouts().await;
                }

                _ = &mut shutdown_fut => {
                    info!("Получен сигнал shutdown для монитора таймаутов");
                    break;
                }
            }
        }

        info!("Монитор таймаутов остановлен");
    }

    /// Проверяет таймауты клиентов
    async fn check_timeouts(&self) {
        let manager = self.client_manager.read().await;

        let timed_out_clients = manager.check_client_timeouts(self.config.ping_timeout_secs);

        if !timed_out_clients.is_empty() {
            warn!("Найдено {} клиентов с истекшим таймаутом", timed_out_clients.len());

            for client_id in timed_out_clients {
                manager.remove_client(client_id);

                self.metrics_collector.increment(
                    "clients_timed_out".to_string(),
                    1.0,
                    Utc::now(),
                );
            }
        }
    }
}

impl TimeoutMonitorHandle {
    /// Создает и запускает монитор таймаутов
    pub fn new(
        config: ServerConfig,
        client_manager: Arc<RwLock<ClientManager>>,
        metrics_collector: Arc<MetricsCollector>,
        shutdown_rx: broadcast::Receiver<()>,
    ) -> Self {
        TimeoutMonitor::new(config, client_manager, metrics_collector, shutdown_rx).start()
    }

    /// Останавливает монитор таймаутов
    pub async fn shutdown(&mut self) {
        info!("Остановка монитора таймаутов...");
        if let Some(handle) = self.task_handle.take() {
            let _ = handle.await;
        }
    }

    /// Запускает монитор таймаутов (ожидание задачи)
    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.monitor.run().await;
        Ok(())
    }
}
