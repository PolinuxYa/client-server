//! Мониторинг и метрики сервера.
//!
//! Этот модуль отвечает за:
//! 1. Мониторинг таймаутов клиентов
//! 2. Сбор метрик производительности
//! 3. Health checks сервера
//! 4. Статистику использования ресурсов

mod timeout;
mod metrics;
mod health;

pub use timeout::{TimeoutMonitor, TimeoutMonitorHandle};
pub use metrics::{ServerMetrics, MetricsCollector, MetricType};
pub use health::{HealthChecker, HealthStatus, HealthReport};
