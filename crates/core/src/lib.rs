//! Lógica pura das ferramentas: sem Tauri, disco ou rede.
pub mod base64;
pub mod br;
mod date;
pub mod diff;
pub mod hash;
pub mod json;
pub mod jwt;
pub mod mock;
pub mod notice;
pub mod qr;
pub mod sql;
pub mod uuid;
pub mod xml;

const MAX_COUNT: u32 = 1000;

fn check_count(count: u32) -> Result<(), String> {
    if (1..=MAX_COUNT).contains(&count) {
        Ok(())
    } else {
        Err(format!("A quantidade deve ficar entre 1 e {MAX_COUNT}."))
    }
}
