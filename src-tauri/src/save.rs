//! Arquivos gerados pelo app, salvos em Downloads sem perguntar onde.
use std::{
    fs::OpenOptions,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

/// Grava `name.ext` em `dir` sem sobrescrever nada: o segundo vira `name (2).ext`.
pub fn unique(dir: &Path, name: &str, ext: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    for n in 1..1000 {
        let file = if n == 1 {
            format!("{name}.{ext}")
        } else {
            format!("{name} ({n}).{ext}")
        };
        let path = dir.join(file);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut out) => {
                return out
                    .write_all(bytes)
                    .map(|()| path)
                    .map_err(|e| format!("Não foi possível salvar o arquivo: {e}"));
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("Não foi possível salvar em {}: {e}", dir.display())),
        }
    }
    Err(format!(
        "Já existem arquivos demais chamados {name} em {}.",
        dir.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_overwrites() {
        let dir = std::env::temp_dir().join(format!("tinker-save-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = unique(&dir, "qr-code", "png", b"1").unwrap();
        let second = unique(&dir, "qr-code", "png", b"2").unwrap();
        let names = [&first, &second].map(|p| p.file_name().unwrap().to_string_lossy().into_owned());
        assert_eq!(names, ["qr-code.png", "qr-code (2).png"]);
        assert_eq!(std::fs::read(&first).unwrap(), b"1");
        assert!(unique(&dir.join("não existe"), "a", "png", b"").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
