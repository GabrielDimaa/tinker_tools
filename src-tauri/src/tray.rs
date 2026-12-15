//! Bandeja opcional: com ela ligada, fechar a janela só a esconde e o MockServer segue respondendo.
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;
use tauri::{
    AppHandle, Manager, Window,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_notification::NotificationExt;
use tinker_core::notice::Notices;

const ID: &str = "main";
/// Identifica o aviso do MockServer entre as notificações do app, para o clique abrir a tela certa.
pub const NOTICE_ID: i32 = 4010;
static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set(app: &AppHandle, enabled: bool) -> Result<(), String> {
    if !enabled {
        ENABLED.store(false, Ordering::Relaxed);
        app.remove_tray_by_id(ID);
        return Ok(());
    }
    if app.tray_by_id(ID).is_some() {
        ENABLED.store(true, Ordering::Relaxed);
        return Ok(());
    }
    let open = MenuItem::with_id(app, "open", "Abrir Tinker Tools", true, None::<&str>);
    let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>);
    let menu = Menu::with_items(
        app,
        &[
            &open.map_err(err)?,
            &PredefinedMenuItem::separator(app).map_err(err)?,
            &quit.map_err(err)?,
        ],
    )
    .map_err(err)?;
    let mut tray = TrayIconBuilder::with_id(ID)
        .tooltip("Tinker Tools")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app).map_err(err)?;
    // Só depois do ícone criado: sem ele, a janela escondida não teria como voltar.
    ENABLED.store(true, Ordering::Relaxed);
    Ok(())
}

fn err(e: tauri::Error) -> String {
    format!(
        "Não foi possível criar o ícone na bandeja ({e}). O sistema pode não ter bandeja; deixe a opção desligada."
    )
}

/// Mostra a janela, também quando ela está escondida na bandeja ou minimizada.
pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Com a bandeja ligada, fechar só esconde a janela. Devolve se o fechamento foi impedido.
pub fn hide_on_close(window: &Window) -> bool {
    if !ENABLED.load(Ordering::Relaxed) {
        return false;
    }
    let _ = window.hide();
    true
}

/// O texto do próximo aviso, ou `None` dentro do intervalo entre avisos. Barato: não consulta a janela.
pub fn next_notice(method: &str) -> Option<String> {
    static NOTICES: Mutex<Option<Notices>> = Mutex::new(None);
    let mut notices = NOTICES.lock().unwrap_or_else(|e| e.into_inner());
    notices.get_or_insert_default().next(Instant::now(), method)
}

/// Mostra o aviso só com a janela escondida ou minimizada. Sem foco não basta: quem testa pelo navegador receberia avisos o tempo todo.
pub fn notify(app: &AppHandle, body: String) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if window.is_visible().unwrap_or(true) && !window.is_minimized().unwrap_or(false) {
        return;
    }
    // Sem permissão para notificar, a requisição continua no log.
    let _ = app
        .notification()
        .builder()
        .id(NOTICE_ID)
        .title("MockServer")
        .body(body)
        .show();
}
