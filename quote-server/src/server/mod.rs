//! Модуль сервера: ядро, builder, типы ошибок.

mod builder;
mod core;
mod error;

pub use builder::{BuilderError, ServerBuilder};
pub use core::QuoteServer;
pub use error::{RuntimeError, ServerError, StartupError};
pub use crate::configs::settings::ServerConfig;
