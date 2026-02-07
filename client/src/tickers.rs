//! Загрузка списка тикеров из файла.

/// Читает файл: по одному тикеру на строку; пустые строки и строки, начинающиеся с `#`, пропускаются.
pub fn load_tickers(path: &str) -> std::io::Result<Vec<String>> {
    let s = std::fs::read_to_string(path)?;
    let list: Vec<String> = s
        .lines()
        .map(|l| l.trim().to_uppercase())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    Ok(list)
}
