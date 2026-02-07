//! Сбор метрик сервера.
//!
//! Отвечает за:
//! 1. Сбор различных метрик производительности
//! 2. Хранение истории метрик
//! 3. Предоставление доступа к метрикам
//! 4. Экспорт метрик для мониторинга

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

/// Тип метрики
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
}

/// Значение метрики
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricValue {
    pub value: f64,
    pub timestamp: DateTime<Utc>,
    pub labels: HashMap<String, String>,
}

/// Метрика
#[derive(Debug, Clone)]
pub struct Metric {
    pub name: String,
    pub metric_type: MetricType,
    pub values: Vec<MetricValue>,
    pub description: String,
}

/// Сборщик метрик
#[derive(Debug, Clone)]
pub struct MetricsCollector {
    metrics: Arc<RwLock<HashMap<String, Metric>>>,
    max_history: usize,
}

/// Метрики сервера
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerMetrics {
    pub start_time: DateTime<Utc>,
    pub uptime_seconds: f64,
    pub connected_clients: usize,
    pub total_clients: usize,
    pub quotes_generated: u64,
    pub quotes_sent: u64,
    pub clients_timed_out: usize,
    pub memory_usage_mb: f64,
    pub cpu_usage_percent: f64,
}

impl MetricsCollector {
    /// Создает новый сборщик метрик
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(RwLock::new(HashMap::new())),
            max_history: 1000,
        }
    }

    /// Регистрирует новую метрику
    pub fn register_metric(
        &self,
        name: String,
        metric_type: MetricType,
        description: String,
    ) {
        let mut metrics = self.metrics.write();
        metrics.insert(
            name.clone(),
            Metric {
                name,
                metric_type,
                values: Vec::new(),
                description,
            },
        );
    }

    /// Увеличивает значение счетчика
    pub fn increment(&self, name: String, value: f64, timestamp: DateTime<Utc>) {
        let mut metrics = self.metrics.write();

        if let Some(metric) = metrics.get_mut(&name) {
            metric.values.push(MetricValue {
                value,
                timestamp,
                labels: HashMap::new(),
            });

            if metric.values.len() > self.max_history {
                metric.values.remove(0);
            }
        }
    }

    /// Устанавливает значение измерителя
    pub fn set_gauge(&self, name: String, value: f64, timestamp: DateTime<Utc>) {
        self.increment(name, value, timestamp);
    }

    /// Возвращает все метрики
    pub fn get_metrics(&self) -> HashMap<String, Metric> {
        self.metrics.read().clone()
    }

    /// Возвращает последнее значение метрики
    pub fn get_last_value(&self, name: &str) -> Option<f64> {
        let metrics = self.metrics.read();
        metrics.get(name).and_then(|m| m.values.last()).map(|v| v.value)
    }

    /// Возвращает статистику за период
    pub fn get_statistics(
        &self,
        name: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Option<Vec<MetricValue>> {
        let metrics = self.metrics.read();
        metrics.get(name).map(|metric| {
            metric.values
                .iter()
                .filter(|v| v.timestamp >= start_time && v.timestamp <= end_time)
                .cloned()
                .collect()
        })
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerMetrics {
    /// Создает новые метрики сервера
    pub fn new(start_time: DateTime<Utc>) -> Self {
        Self {
            start_time,
            uptime_seconds: 0.0,
            connected_clients: 0,
            total_clients: 0,
            quotes_generated: 0,
            quotes_sent: 0,
            clients_timed_out: 0,
            memory_usage_mb: 0.0,
            cpu_usage_percent: 0.0,
        }
    }

    /// Обновляет время работы
    pub fn update_uptime(&mut self) {
        let now = Utc::now();
        self.uptime_seconds = now.signed_duration_since(self.start_time).num_seconds() as f64;
    }

    /// Экспортирует метрики в JSON
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}
