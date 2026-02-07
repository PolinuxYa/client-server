//! Регистрация клиентов, сессии, рассылка котировок по UDP, таймауты.

mod error;
mod manager;
mod registry;
mod session;

pub use error::{ClientError, ClientRegistrationError, ClientTimeoutError};
pub use manager::ClientManager;
pub use registry::ClientRegistry;
pub use session::{ClientConfig, ClientSession};
