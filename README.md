# Практика: Quote Server и Quote Client

Два приложения для потоковой передачи котировок акций по TCP/UDP с многопоточностью на `std::thread`, `std::sync::mpsc` и `std::net`.

---

## Дерево проекта

```
pract/
├── README.md
├── Cargo.toml
├── client/                          # Клиент котировок
│   ├── Cargo.toml
│   ├── tickers.txt                  # Пример файла тикеров
│   └── src/
│       ├── main.rs                  # Точка входа
│       ├── lib.rs                   # Модули и реэкспорт
│       ├── cli.rs                   # Аргументы командной строки (clap)
│       ├── tickers.rs               # Загрузка тикеров из файла
│       ├── tcp.rs                   # Подключение по TCP, команда STREAM
│       ├── udp.rs                   # Приём UDP-котировок
│       └── ping.rs                 # Поток отправки PING (Keep-Alive)
│
├── common/                          # Общий протокол (quote-common)
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       └── protocol.rs             # StockQuote, Command, ошибки
│
├── quote-server/                    # Сервер котировок
│   ├── Cargo.toml
│   ├── configs/
│   │   └── tickers.txt             # Список тикеров сервера
│   └── src/
│       ├── main.rs                  # Точка входа, clap, ctrlc
│       ├── lib.rs                   # Описание крейта и компонентов
│       ├── server/                  # Ядро и сборка
│       │   ├── mod.rs
│       │   ├── core.rs              # Запуск потоков (генератор, рассылка, TCP, UDP, монитор)
│       │   ├── builder.rs           # ServerBuilder
│       │   └── error.rs             # ServerError, StartupError, RuntimeError
│       ├── network/                 # Сеть
│       │   ├── mod.rs
│       │   ├── tcp_server.rs        # TcpListener, приём подключений, команды STREAM/PING/LIST/HELP/STOP
│       │   ├── udp_server.rs        # UDP PING/PONG, обновление last_ping
│       │   └── handler.rs
│       ├── generator/               # Генератор котировок
│       │   ├── mod.rs
│       │   ├── engine.rs            # Случайное блуждание цен, отправка в mpsc
│       │   ├── config.rs
│       │   └── models.rs
│       ├── client/                  # Менеджер клиентов на сервере
│       │   ├── mod.rs
│       │   ├── manager.rs           # Регистрация, broadcast_quote, таймауты
│       │   ├── session.rs           # ClientSession (тикеры, last_ping)
│       │   ├── registry.rs
│       │   └── error.rs
│       ├── configs/                 # Конфигурация
│       │   ├── mod.rs
│       │   ├── loader.rs
│       │   └── settings.rs          # ServerConfig, ServerSettings
│       ├── config/                  # Реэкспорт конфига, default.toml
│       └── monitor/                 # Мониторинг (health, metrics, timeout)
│           ├── mod.rs
│           ├── health.rs
│           ├── metrics.rs
│           └── timeout.rs
│
└── src/
    └── main.rs                      # Корневой пакет pract (при необходимости)
```

---

## о проектах

### quote-server (сервер котировок)

- **Назначение:** принимает TCP-подключения, обрабатывает команды (STREAM, PING, LIST, HELP, STOP), генерирует котировки и рассылает их подписанным клиентам по UDP. Поддерживает Keep-Alive по таймауту PING.
- **Стек:** `std::thread`, `std::sync::mpsc`, `std::net` (TcpListener, TcpStream, UdpSocket), без tokio/async.
- **Потоки:** генератор котировок, рассылка из канала по клиентам, цикл accept (TCP), приём PING (UDP), монитор таймаутов; для каждого TCP-клиента — отдельный поток обработки команд.
- **Запуск:** из каталога `quote-server`:
  ```bash
  cargo run -- [--bind 127.0.0.1:7878] [--ping-addr 127.0.0.1:7879] [--ticker-file configs/tickers.txt] ...
  ```
  По умолчанию TCP: `127.0.0.1:7878`, UDP (PING): `127.0.0.1:7879`. Остановка: Ctrl+C.

### client (клиент котировок)

- **Назначение:** подключается к серверу по TCP, отправляет команду STREAM с адресом для UDP и списком тикеров из файла, принимает котировки по UDP и выводит их в консоль; в отдельном потоке периодически отправляет PING на сервер (Keep-Alive).
- **Зависимости:** крейт `quote-common` (общий протокол: `StockQuote`, сериализация JSON).
- **Модули:** `cli` (аргументы), `tickers` (чтение файла тикеров), `tcp` (STREAM), `udp` (приём), `ping` (поток PING).
- **Запуск:** из каталога `client`:
  ```bash
  cargo run -- --tickers tickers.txt
  # или с явными параметрами:
  cargo run -- --server 127.0.0.1:7878 --udp 127.0.0.1:9000 --ping-addr 127.0.0.1:7879 --tickers tickers.txt
  ```
  Остановка: Ctrl+C.

### common (quote-common)

- **Назначение:** общие типы протокола для сервера и клиента.
- **Содержимое:** `StockQuote` (котировка с полями ticker, price, bid, ask, volume, timestamp, change, change_percent), `Command`, `ProtocolError`; сериализация/десериализация (serde).

---

## Сборка

Каждый проект собирается отдельно (workspace в корне не обязателен):

```bash
cd quote-server && cargo build
cd ../client && cargo build
```

Для клиента нужен собранный или запущенный сервер при проверке подключения; библиотека `common` подтягивается по `path = "../common"`.

---

## Основные функции по ТЗ

| Требование | Реализация |
|------------|------------|
| Два приложения: server и client | `quote-server` (бинарник `quote-server`), `client` (бинарник `client`) |
| Сервер слушает TCP-порт | `TcpServer::new()` → `TcpListener::bind(bind_addr)` |
| Клиент подключается по TCP и отправляет команду | `send_stream_command()` → STREAM \<udp\> \<тикеры…\> |
| Клиент читает файл тикеров и использует их для фильтрации | `load_tickers(path)`; тикеры передаются в STREAM; сервер рассылает только по подписке |
| Клиент получает UDP только по запрошенным тикерам | `ClientManager::broadcast_quote()` → отправка только если `subscribed_to_ticker(&quote.ticker)` |
| Клиент отправляет PING | Поток `run_ping_thread()` раз в ~2 с на `--ping-addr` |
| Таймаут при отсутствии PING | Монитор в `core.rs` вызывает `check_client_timeouts()` и `remove_client()` |
| Многопоточность: генератор и потоки по клиентам | Отдельный поток генератора; отдельный поток на каждое TCP-подключение; поток рассылки, UDP, монитор |
