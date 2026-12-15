//! Pontes finas entre a interface e o core. `async` tira o trabalho da thread da janela.
use crate::{
    journal::{self, Journal},
    pulls::{self, Kind, Page, Pulls},
    save, update,
};
use tauri::{AppHandle, Manager, State, ipc::Channel};
use tauri_plugin_notification::NotificationExt;
use tinker_core::{
    base64,
    br::{self, Check, Doc},
    diff::{self, Report},
    hash::{self, Hashes},
    json,
    jwt::{self, Jwt},
    qr::{self, Qr, Security},
    sql::{self, Dialect},
    uuid::{self, Format, Version},
    xml,
};
use tinker_mock::{Config, Detail, MockServer, Resent, Status};

#[tauri::command(async)]
pub fn uuid_generate(version: Version, format: Format, count: u32) -> Result<Vec<String>, String> {
    uuid::generate(version, format, count)
}

#[tauri::command(async)]
pub fn hash_text(text: String, key: String, base64: bool) -> Hashes {
    hash::all(&text, &key, base64)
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
pub fn xml_format(text: String) -> Result<String, String> {
    xml::format(&text)
}

#[tauri::command(async)]
pub fn xml_minify(text: String) -> Result<String, String> {
    xml::minify(&text)
}

#[tauri::command(async)]
pub fn sql_format(text: String, dialect: Dialect) -> Result<String, String> {
    sql::format(&text, dialect)
}

#[tauri::command(async)]
pub fn sql_minify(text: String, dialect: Dialect) -> Result<String, String> {
    sql::minify(&text, dialect)
}

#[tauri::command(async)]
pub fn qr_text(text: String) -> Result<Qr, String> {
    qr::encode(&text)
}

#[tauri::command(async)]
pub fn qr_wifi(ssid: String, password: String, security: Security) -> Result<Qr, String> {
    qr::encode(&qr::wifi(&ssid, &password, security)?)
}

/// Devolve o nome com que o arquivo foi salvo em Downloads.
#[tauri::command(async)]
pub fn qr_save(app: AppHandle, svg: bool, bytes: Vec<u8>) -> Result<String, String> {
    let dir = app.path().download_dir().map_err(|e| e.to_string())?;
    let path = save::unique(&dir, "qr-code", if svg { "svg" } else { "png" }, &bytes)?;
    Ok(path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned())
}

#[tauri::command(async)]
pub fn br_generate(
    doc: Doc,
    uf: String,
    variant: String,
    masked: bool,
    count: u32,
) -> Result<Vec<String>, String> {
    br::generate(doc, &uf, &variant, masked, count)
}

#[tauri::command(async)]
pub fn br_check(doc: Doc, uf: String, text: String) -> Check {
    br::check(doc, &uf, &text)
}

#[tauri::command(async)]
pub fn br_profile(company: bool, uf: String) -> Result<Vec<(&'static str, String)>, String> {
    if company {
        br::profile::company(&uf)
    } else {
        br::profile::person(&uf)
    }
}

#[tauri::command(async)]
pub fn br_emails(count: u32) -> Result<Vec<String>, String> {
    br::profile::emails(count)
}

#[tauri::command(async)]
pub fn payload_diff(left: String, right: String) -> Result<Report, String> {
    diff::compare(&left, &right)
}

#[tauri::command(async)]
pub fn mock_config(mock: State<'_, MockServer>) -> Result<Config, String> {
    mock.config()
}

#[tauri::command(async)]
pub fn mock_save(mock: State<'_, MockServer>, config: Config) -> Result<(), String> {
    mock.save(config)
}

#[tauri::command(async)]
pub fn mock_status(mock: State<'_, MockServer>) -> Status {
    mock.status()
}

#[tauri::command]
pub async fn mock_start(mock: State<'_, MockServer>) -> Result<u16, String> {
    mock.start().await
}

#[tauri::command(async)]
pub fn mock_stop(mock: State<'_, MockServer>) {
    mock.stop();
}

#[tauri::command(async)]
pub fn mock_request(mock: State<'_, MockServer>, id: u64) -> Result<Detail, String> {
    mock.request(id)
}

#[tauri::command(async)]
pub fn mock_clear(mock: State<'_, MockServer>) {
    mock.clear();
}

#[tauri::command(async)]
pub fn mock_restart_sequences(mock: State<'_, MockServer>) {
    mock.restart_sequences();
}

#[tauri::command]
pub async fn mock_resend(mock: State<'_, MockServer>, id: u64, url: String) -> Result<Resent, String> {
    mock.resend(id, &url).await
}

#[tauri::command]
pub async fn mock_open_tunnel(mock: State<'_, MockServer>) -> Result<String, String> {
    mock.open_tunnel().await
}

#[tauri::command(async)]
pub fn mock_close_tunnel(mock: State<'_, MockServer>) {
    mock.close_tunnel();
}

#[tauri::command(async)]
pub fn journal_read(app: AppHandle, since: i64, until: i64) -> Result<Journal, String> {
    let home = app.path().home_dir().map_err(|e| e.to_string())?;
    journal::read(&journal::roots(home), since, until)
}

#[tauri::command(async)]
pub fn pulls_fetch(merged_since: &str) -> Result<Pulls, String> {
    pulls::fetch(merged_since)
}

#[tauri::command(async)]
pub fn pulls_history(kind: Kind, since: &str, until: &str, after: Option<&str>) -> Result<Page, String> {
    pulls::history(kind, since, until, after)
}

#[tauri::command(async)]
pub fn pulls_open(url: &str) -> Result<(), String> {
    pulls::open(url)
}

#[tauri::command(async)]
pub fn journal_open(repo: &str, hash: &str) -> Result<(), String> {
    journal::open(repo, hash)
}

#[tauri::command(async)]
pub fn notify(app: AppHandle, title: &str, body: &str) -> Result<(), String> {
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub async fn update_check(app: AppHandle) -> Result<Option<String>, String> {
    update::check(app).await
}

#[tauri::command(async)]
pub async fn update_install(app: AppHandle, progress: Channel<u64>) -> Result<(), String> {
    update::install(app, progress).await
}

#[tauri::command(async)]
pub fn tray_set(app: AppHandle, enabled: bool) -> Result<(), String> {
    crate::tray::set(&app, enabled)
}
