//! TCP‑сервер: приём подключений и обработка команд (STREAM, PING, LIST, HELP, STOP).
//! На разрыв соединения реагируем выходом из цикла обработки строк (ошибка чтения/записи).

use crate::client::ClientManager;
use crate::configs::settings::ServerConfig;
use log::{debug, error, info};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

/// Пауза между попытками accept при WouldBlock (мс).
const ACCEPT_POLL_SLEEP_MS: u64 = 10;

/// Слушает порт и для каждого клиента создаёт отдельный поток.
pub struct TcpServer {
    listener: TcpListener,
    client_manager: Arc<Mutex<ClientManager>>,
}

impl TcpServer {
    /// Привязывает сокет к `config.bind_addr`, переводит в non-blocking режим.
    pub fn new(config: &ServerConfig, client_manager: Arc<Mutex<ClientManager>>) -> Self {
        let listener = TcpListener::bind(config.bind_addr)
            .expect("Не удалось привязать TCP сокет");
        listener.set_nonblocking(true).expect("set_nonblocking");
        info!("TCP сервер привязан к {}", config.bind_addr);
        Self {
            listener,
            client_manager,
        }
    }

    /// Один вызов accept (non-blocking). Вызывать в цикле из потока.
    pub fn accept_one(&self) {
        match self.listener.accept() {
            Ok((stream, addr)) => {
                info!("Новое подключение от {}", addr);
                let client_manager = Arc::clone(&self.client_manager);
                thread::spawn(move || {
                    Self::handle_client(stream, addr, client_manager);
                });
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(std::time::Duration::from_millis(ACCEPT_POLL_SLEEP_MS));
            }
            Err(e) => {
                error!("Ошибка accept: {}", e);
            }
        }
    }

    fn handle_client(
        stream: TcpStream,
        addr: std::net::SocketAddr,
        client_manager: Arc<Mutex<ClientManager>>,
    ) {
        let (reader, mut writer) = match stream.try_clone() {
            Ok(dup) => (BufReader::new(dup), BufWriter::new(stream)),
            Err(e) => {
                error!("try_clone failed {}: {}", addr, e);
                return;
            }
        };

        let welcome = "Добро пожаловать на Quote Server!\nКоманды: STREAM, PING, LIST, HELP, STOP\n> ";
        let _ = writer.write_all(welcome.as_bytes());
        let _ = writer.flush();

        let mut lines = reader.lines();
        while let Some(line_result) = lines.next() {
            let line = match line_result {
                Ok(l) => l,
                Err(e) => {
                    error!("Чтение от {}: {} — разрыв соединения", addr, e);
                    break;
                }
            };
            let command = line.trim();
            if command.is_empty() {
                if writer.write_all(b"> ").and_then(|_| writer.flush()).is_err() {
                    error!("Запись к {}: разрыв соединения", addr);
                    break;
                }
                continue;
            }
            debug!("Команда от {}: {}", addr, command);

            match Self::process_command(command, addr, &client_manager) {
                Ok(response) => {
                    if writer
                        .write_all(response.as_bytes())
                        .and_then(|_| writer.write_all(b"\n> "))
                        .and_then(|_| writer.flush())
                        .is_err()
                    {
                        error!("Запись к {}: разрыв соединения", addr);
                        break;
                    }
                }
                Err(e) => {
                    let _ = writer.write_all(format!("Ошибка: {}\n> ", e).as_bytes());
                    let _ = writer.flush();
                }
            }
        }
        debug!("Клиент {} отключился", addr);
    }

    fn process_command(
        command: &str,
        addr: std::net::SocketAddr,
        client_manager: &Arc<Mutex<ClientManager>>,
    ) -> Result<String, String> {
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            return Err("Пустая команда".to_string());
        }

        let manager = match client_manager.lock() {
            Ok(m) => m,
            Err(_) => return Err("Сервер перегружен".to_string()),
        };
        let supported = manager.supported_tickers();

        match parts[0].to_uppercase().as_str() {
            "STREAM" => {
                if parts.len() < 3 {
                    return Err("STREAM <udp-адрес> <тикер1> [тикер2...]".to_string());
                }
                let udp_addr: std::net::SocketAddr = parts[1]
                    .parse()
                    .map_err(|e: std::net::AddrParseError| e.to_string())?;
                let tickers: Vec<String> = parts[2..]
                    .iter()
                    .map(|s| s.to_uppercase())
                    .filter(|t| supported.contains(t))
                    .map(String::from)
                    .collect();
                if tickers.is_empty() {
                    return Err("Нет допустимых тикеров".to_string());
                }
                let client_id = manager
                    .register_client(addr, udp_addr, tickers)
                    .map_err(|e| e.to_string())?;
                Ok(format!("OK Client ID: {}", client_id))
            }
            "PING" => Ok("PONG".to_string()),
            "LIST" => Ok(format!("Поддерживаемые тикеры: {}", supported.join(", "))),
            "HELP" => Ok("Команды: STREAM <udp> <тикеры>, PING, LIST, HELP, STOP".to_string()),
            "STOP" => Ok("BYE".to_string()),
            _ => Err("Неизвестная команда".to_string()),
        }
    }
}
