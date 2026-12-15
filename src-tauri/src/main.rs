// Sem janela de console no Windows em release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod journal;
mod process;
mod pulls;
mod save;
mod update;

use tauri::{Manager, RunEvent};
use tinker_mock::MockServer;

fn main() {
    // Aberto pelo Finder, o app não recebe o PATH do terminal, e o gh e o cloudflared costumam vir do Homebrew.
    #[cfg(target_os = "macos")]
    unsafe {
        // Seguro: nenhuma outra thread existe ainda.
        let path = std::env::var("PATH").unwrap_or_default();
        std::env::set_var("PATH", format!("{path}:/opt/homebrew/bin:/usr/local/bin"));
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            app.manage(MockServer::open(
                app.path().app_config_dir()?.join("mock-server.json"),
            ));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::uuid_generate,
            commands::hash_text,
            commands::base64_encode,
            commands::base64_decode,
            commands::jwt_decode,
            commands::json_format,
            commands::json_minify,
            commands::xml_format,
            commands::xml_minify,
            commands::qr_text,
            commands::qr_wifi,
            commands::qr_save,
            commands::sql_format,
            commands::sql_minify,
            commands::br_generate,
            commands::br_check,
            commands::br_profile,
            commands::br_emails,
            commands::payload_diff,
            commands::mock_config,
            commands::mock_save,
            commands::mock_status,
            commands::mock_start,
            commands::mock_stop,
            commands::mock_request,
            commands::mock_clear,
            commands::mock_restart_sequences,
            commands::mock_resend,
            commands::mock_open_tunnel,
            commands::mock_close_tunnel,
            commands::journal_read,
            commands::journal_open,
            commands::pulls_fetch,
            commands::pulls_open,
            commands::pulls_history,
            commands::notify,
            commands::update_check,
            commands::update_install,
        ])
        .build(tauri::generate_context!())
        .expect("falha ao iniciar o Tinker Tools")
        .run(|app, event| {
            // O processo termina sem descartar o estado, então o cloudflared precisa ser encerrado aqui.
            if let RunEvent::Exit = event {
                app.state::<MockServer>().stop();
            }
        });
}
