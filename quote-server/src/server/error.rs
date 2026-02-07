//! Типы ошибок сервера.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("Ошибка инициализации: {0}")]
    Initialization(String),
    #[error("Ошибка запуска: {0}")]
    Startup(#[from] StartupError),
    #[error("Ошибка выполнения: {0}")]
    Runtime(#[from] RuntimeError),
    #[error("Ошибка компонента: {0}")]
    Component(String),
    #[error("IO ошибка: {0}")]
    Io(#[from] std::io::Error),
    #[error("Ошибка конфигурации: {0}")]
    Config(String),
}

#[derive(Debug, Error)]
pub enum StartupError {
    #[error("Не удалось инициализировать генератор: {0}")]
    GeneratorInit(String),
    #[error("Не удалось привязать TCP сокет: {0}")]
    TcpBind(String),
    #[error("Не удалось привязать UDP сокет: {0}")]
    UdpBind(String),
    #[error("Не удалось создать канал: {0}")]
    ChannelCreate(String),
    #[error("Неверная конфигурация: {0}")]
    InvalidConfig(String),
}

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("Генератор неожиданно остановился: {0}")]
    GeneratorStopped(String),
    #[error("TCP сервер неожиданно остановился: {0}")]
    TcpServerStopped(String),
    #[error("UDP сервер неожиданно остановился: {0}")]
    UdpServerStopped(String),
    #[error("Монитор неожиданно остановился: {0}")]
    MonitorStopped(String),
    #[error("Ошибка менеджера клиентов: {0}")]
    ClientManager(String),
    #[error("Ошибка широковещательного канала: {0}")]
    BroadcastError(String),
}
