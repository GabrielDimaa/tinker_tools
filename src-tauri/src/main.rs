// Sem janela de console no Windows em release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod journal;
mod process;
mod pulls;
mod save;
mod tray;
mod update;

use tauri::{Emitter, Manager, RunEvent, WindowEvent};
use tauri_plugin_notification::NotificationExt;
use tinker_mock::MockServer;
// Sem isto, o Cargo avisa de dependência sem uso em desenvolvimento, onde a instância única fica desligada (veja abaixo).
#[cfg(debug_assertions)]
use tauri_plugin_single_instance as _;

fn main() {
    // Aberto pelo Finder, o app não recebe o PATH do terminal, e o gh e o cloudflared costumam vir do Homebrew.
    #[cfg(target_os = "macos")]
    unsafe {
        // Seguro: nenhuma outra thread existe ainda.
        let path = std::env::var("PATH").unwrap_or_default();
        std::env::set_var("PATH", format!("{path}:/opt/homebrew/bin:/usr/local/bin"));
    }
    let builder = tauri::Builder::default();
    // Abrir o app de novo traz a janela que já existe, até escondida na bandeja.
    // Só em release: em desenvolvimento o identificador é o mesmo do app instalado.
    #[cfg(not(debug_assertions))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| tray::show(app)));
    builder
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let mock = MockServer::open(app.path().app_config_dir()?.join("mock-server.json"));
            let handle = app.handle().clone();
            mock.on_request(move |method, _| {
                // O limite vem antes: numa rajada, só um aviso a cada 10 s chega a consultar a janela.
                if let Some(body) = tray::next_notice(method) {
                    let handle = handle.clone();
                    // Fora da resposta: consultar a janela espera pela thread da interface.
                    tauri::async_runtime::spawn_blocking(move || tray::notify(&handle, body));
                }
            });
            app.manage(mock);
            let handle = app.handle().clone();
            // shortcut: o Windows só avisa o clique enquanto o aviso está na tela, não depois que vai para a Central de Notificações; tratar a ativação pela Central se alguém sentir falta.
            let _ = app.notification().on_action(move |action| {
                if action.action_id() == "tap"
                    && action.notification().is_some_and(|n| n.id() == tray::NOTICE_ID)
                {
                    tray::show(&handle);
                    let _ = handle.emit("open-tool", "mock");
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && tray::hide_on_close(window)
            {
                api.prevent_close();
            }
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
            commands::tray_set,
        ])
        .build(tauri::generate_context!())
        .expect("falha ao iniciar o Tinker Tools")
        .run(|app, event| {
            // O processo termina sem descartar o estado, então o cloudflared precisa ser encerrado aqui.
            if let RunEvent::Exit = event {
                app.state::<MockServer>().stop();
            }
            // No macOS, abrir o app de novo ou clicar no Dock chega aqui, e não na instância única.
            #[cfg(target_os = "macos")]
            if let RunEvent::Reopen { .. } = event {
                tray::show(app);
            }
        });
}
