//! Configurações em JSON na pasta do app.
use serde::{Serialize, de::DeserializeOwned};
use std::{fs, io, path::Path};

/// Arquivo ausente vira o valor padrão. Arquivo ilegível é erro, para quem chama não gravar por cima dele.
pub fn load<T: DeserializeOwned + Default>(file: &Path) -> Result<T, String> {
    match fs::read_to_string(file) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| unreadable(file, e)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(unreadable(file, e)),
    }
}

pub fn unreadable(file: &Path, reason: impl std::fmt::Display) -> String {
    format!(
        "Não foi possível ler {}. Corrija ou apague o arquivo e abra o app de novo. {reason}",
        file.display()
    )
}

/// Grava ao lado e renomeia, para uma queda no meio não perder o conteúdo.
pub fn save(file: &Path, value: &impl Serialize) -> Result<(), String> {
    let write = || {
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let temp = file.with_extension("json.tmp");
        fs::write(&temp, serde_json::to_string_pretty(value)?)?;
        fs::rename(temp, file)
    };
    write().map_err(|e: io::Error| format!("Não foi possível gravar {}: {e}", file.display()))
}
