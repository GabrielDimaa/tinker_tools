//! Atualização pelas releases do GitHub. A assinatura é conferida antes de instalar.
use tauri::{AppHandle, Manager, ipc::Channel};
use tauri_plugin_updater::{Update, UpdaterExt};
use tinker_mock::MockServer;

/// A versão nova, se houver.
pub async fn check(app: AppHandle) -> Result<Option<String>, String> {
    // Em desenvolvimento não há instalador para substituir.
    if cfg!(debug_assertions) {
        return Ok(None);
    }
    Ok(find(&app).await?.map(|update| update.version))
}

/// Baixa, instala e reabre o app. `progress` recebe a porcentagem baixada.
pub async fn install(app: AppHandle, progress: Channel<u64>) -> Result<(), String> {
    let update = find(&app)
        .await?
        .ok_or("A atualização não está mais disponível.")?;
    let (mut done, mut sent) = (0, 0);
    update
        .download_and_install(
            |chunk, total| {
                done += chunk as u64;
                let percent = total.map_or(0, |total| done * 100 / total.max(1));
                if percent > sent {
                    sent = percent;
                    // Sem a porcentagem, o download continua valendo.
                    let _ = progress.send(percent);
                }
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    // No Windows, o instalador já encerrou este processo e reabre o app sozinho.
    app.restart()
}

async fn find(app: &AppHandle) -> Result<Option<Update>, String> {
    let handle = app.clone();
    app.updater_builder()
        // No Windows, o processo sai direto, sem passar pelo `RunEvent::Exit` que encerra o cloudflared.
        .on_before_exit(move || {
            handle.state::<MockServer>().stop();
            handle.cleanup_before_exit();
        })
        .build()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())
}
