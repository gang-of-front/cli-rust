use colored::*;
use std::path::Path;

#[cfg(test)]
mod utils_test;

/// Verifica se um arquivo existe remotamente
pub async fn verify_remote_file(url: &str) -> anyhow::Result<bool> {
    let client = reqwest::Client::new();
    let response = client.head(url).send().await?;
    Ok(response.status().is_success())
}

/// Lista arquivos em um diretório recursivamente
pub fn list_files(dir: &Path) -> anyhow::Result<Vec<std::path::PathBuf>> {
    let mut files = Vec::new();

    if !dir.exists() {
        anyhow::bail!("Diretório não existe: {}", dir.display());
    }

    if !dir.is_dir() {
        anyhow::bail!("Caminho não é um diretório: {}", dir.display());
    }

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            files.extend(list_files(&path)?);
        } else {
            files.push(path);
        }
    }

    Ok(files)
}

/// Formata tamanho de arquivo em formato legível
#[allow(dead_code)]
pub fn format_file_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    format!("{:.2} {}", size, UNITS[unit_index])
}

/// Mostra progresso de upload
pub fn show_progress(current: usize, total: usize, filename: &str) {
    let percentage = (current as f64 / total as f64 * 100.0) as usize;
    let bar_length = 30;
    let filled = (percentage as f64 / 100.0 * bar_length as f64) as usize;
    let _bar = "█".repeat(filled) + &"░".repeat(bar_length - filled);

    print!(
        "\r{} [{}/{}] {}% {}",
        "📤".bright_cyan(),
        current,
        total,
        percentage,
        filename.bright_white()
    );

    if current == total {
        println!();
    }
}
