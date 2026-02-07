//! Подключение к TCP-серверу и отправка команды STREAM.
//! Сетевые ошибки (таймаут, разрыв, отказ в подключении) возвращаются как `Err(String)`.

use std::io::{BufRead, BufReader, BufWriter, Write};
use std::net::TcpStream;

/// Подключается к серверу, отправляет `STREAM <udp_addr> <тикеры...>`, читает ответ.
/// При разрыве соединения или невалидном ответе возвращает ошибку.
pub fn send_stream_command(
    server: &str,
    udp_addr: &str,
    tickers: &[String],
) -> Result<(), String> {
    let stream = TcpStream::connect(server).map_err(|e| format!("TCP: {}", e))?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| format!("try_clone: {}", e))?);
    let mut writer = BufWriter::new(stream);

    let cmd = format!("STREAM {} {}\n", udp_addr, tickers.join(" "));
    writer.write_all(cmd.as_bytes()).map_err(|e| format!("write: {}", e))?;
    writer.flush().map_err(|e| format!("flush: {}", e))?;

    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| format!("read: {}", e))?;
    let line = line.trim();
    if line.starts_with("OK") {
        println!("Подписка оформлена: {}", line);
        return Ok(());
    }
    if line.starts_with("Ошибка") || line.to_uppercase().starts_with("ERROR") {
        return Err(line.to_string());
    }
    println!("Ответ сервера: {}", line);
    Ok(())
}
