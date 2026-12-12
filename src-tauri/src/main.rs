// Sem janela de console no Windows em release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::uuid_generate,
            commands::hash_text,
            commands::base64_encode,
            commands::base64_decode,
            commands::jwt_decode,
            commands::json_format,
            commands::json_minify,
            commands::sql_format,
            commands::sql_minify,
        ])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar o Tinker Tools");
}
