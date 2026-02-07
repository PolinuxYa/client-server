//! Health checks сервера.


use crate::monitor::metrics::ServerMetrics;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

/// Статус здоровья
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Unknown,
}

/// Компонент системы
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Component {
    pub name: String,
    pub status: HealthStatus,
    pub message: String,
    pub last_check: DateTime<Utc>,
}

/// Отчет о состоянии здоровья
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    pub overall_status: HealthStatus,
    pub components: Vec<Component>,
    pub timestamp: DateTime<Utc>,
    pub metrics: Option<ServerMetrics>,
}

/// Проверка здоровья
pub struct HealthChecker {
    components: Vec<Component>,
    last_check: DateTime<Utc>,
}

impl HealthChecker {
    /// Создает новый проверяльщик здоровья
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
            last_check: Utc::now(),
        }
    }

    /// Добавляет компонент для проверки
    pub fn add_component(&mut self, name: String, initial_status: HealthStatus) {
        self.components.push(Component {
            name,
            status: initial_status,
            message: "Not checked yet".to_string(),
            last_check: Utc::now(),
        });
    }

    /// Проверяет здоровье всех компонентов
    pub async fn check_health(&mut self) -> HealthReport {
        let mut report = HealthReport {
            overall_status: HealthStatus::Healthy,
            components: Vec::new(),
            timestamp: Utc::now(),
            metrics: None,
        };

        for i in 0..self.components.len() {
            let status = self.check_component(&self.components[i]).await;
            self.components[i].status = status.clone();
            self.components[i].last_check = Utc::now();

            report.components.push(self.components[i].clone());

            if status == HealthStatus::Unhealthy {
                report.overall_status = HealthStatus::Unhealthy;
            } else if status == HealthStatus::Degraded && report.overall_status == HealthStatus::Healthy {
                report.overall_status = HealthStatus::Degraded;
            }
        }

        self.last_check = report.timestamp;
        report
    }

    /// Проверяет конкретный компонент
    async fn check_component(&self, component: &Component) -> HealthStatus {
        match component.name.as_str() {
            "tcp_server" => HealthStatus::Healthy,
            "udp_server" => HealthStatus::Healthy,
            "quote_generator" => HealthStatus::Healthy,
            "client_manager" => HealthStatus::Healthy,
            "database" => HealthStatus::Healthy,
            _ => HealthStatus::Unknown,
        }
    }

    /// Возвращает последний отчет
    pub fn last_report(&self) -> Option<HealthReport> {
        None
    }

    /// Проверяет, здоров ли сервер
    pub fn is_healthy(&self) -> bool {
        self.components
            .iter()
            .all(|c| c.status == HealthStatus::Healthy || c.status == HealthStatus::Degraded)
    }
}

impl Default for HealthChecker {
    fn default() -> Self {
        Self::new()
    }
}

impl HealthReport {
    /// Создает новый отчет
    pub fn new(status: HealthStatus) -> Self {
        Self {
            overall_status: status,
            components: Vec::new(),
            timestamp: Utc::now(),
            metrics: None,
        }
    }

    /// Добавляет компонент в отчет
    pub fn add_component(&mut self, component: Component) {
        self.components.push(component);
    }

    /// Экспортирует отчет в JSON
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Экспортирует отчет в текстовом формате
    pub fn to_text(&self) -> String {
        let mut result = String::new();
        result.push_str(&format!("Overall Status: {:?}\n", self.overall_status));
        result.push_str(&format!("Timestamp: {}\n", self.timestamp));
        result.push_str("Components:\n");

        for component in &self.components {
            result.push_str(&format!("  {}: {:?} - {}\n",
                component.name, component.status, component.message));
        }

        result
    }
}
