//! Pontes finas entre a interface e o core. `async` tira o trabalho da thread da janela.
use tinker_core::{
    base64,
    hash::{self, Hashes},
    json,
    jwt::{self, Jwt},
    sql::{self, Dialect},
    uuid::{self, Format, Version},
};

#[tauri::command(async)]
pub fn uuid_generate(version: Version, format: Format, count: u32) -> Result<Vec<String>, String> {
    uuid::generate(version, format, count)
}

#[tauri::command(async)]
pub fn hash_text(text: String) -> Hashes {
    hash::all(&text)
}

#[tauri::command(async)]
pub fn base64_encode(text: String, url_safe: bool) -> String {
    base64::encode(&text, url_safe)
}

#[tauri::command(async)]
pub fn base64_decode(text: String) -> Result<String, String> {
    base64::decode(&text)
}

#[tauri::command(async)]
pub fn jwt_decode(token: String) -> Result<Jwt, String> {
    jwt::decode(&token)
}

#[tauri::command(async)]
pub fn json_format(text: String) -> Result<String, String> {
    json::format(&text)
}

#[tauri::command(async)]
pub fn json_minify(text: String) -> Result<String, String> {
    json::minify(&text)
}

#[tauri::command(async)]
pub fn sql_format(text: String, dialect: Dialect) -> Result<String, String> {
    sql::format(&text, dialect)
}

#[tauri::command(async)]
pub fn sql_minify(text: String, dialect: Dialect) -> Result<String, String> {
    sql::minify(&text, dialect)
}
