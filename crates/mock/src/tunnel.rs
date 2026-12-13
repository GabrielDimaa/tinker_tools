//! Túnel rápido do cloudflared: sem conta, com um endereço novo a cada vez.
use std::{io, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::{Child, Command},
    time::timeout,
};

const TIMEOUT: Duration = Duration::from_secs(30);

pub struct Tunnel {
    pub url: String,
    /// shortcut: se o app for morto à força, o processo sobra; usar um job object se isso incomodar.
    child: Child,
}

impl Tunnel {
    pub async fn open(program: &str, port: u16) -> Result<Self, String> {
        let mut command = Command::new(program);
        command.args([
            "tunnel",
            "--no-autoupdate",
            "--url",
            &format!("http://127.0.0.1:{port}"),
        ]);
        Self::spawn(command).await
    }

    async fn spawn(mut command: Command) -> Result<Self, String> {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(windows)]
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: sem janela de console
        let mut child = command.spawn().map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => {
                "O cloudflared não está instalado. Instale-o e abra o app de novo.".to_string()
            }
            _ => format!("Não foi possível executar o cloudflared: {e}"),
        })?;

        let mut lines = BufReader::new(child.stderr.take().expect("stderr foi redirecionado")).lines();
        let mut last = String::new();
        let search = async {
            while let Ok(Some(line)) = lines.next_line().await {
                if let Some(url) = find_url(&line) {
                    return Some(url);
                }
                last = line;
            }
            None
        };
        let url = timeout(TIMEOUT, search)
            .await
            .map_err(|_| "O cloudflared não criou o endereço em 30 segundos.")?
            .ok_or_else(|| format!("O cloudflared encerrou sem criar o endereço. {last}"))?;
        // Continua lendo: com o pipe cheio, o cloudflared travaria. Termina junto com o processo.
        tokio::spawn(async move { while let Ok(Some(_)) = lines.next_line().await {} });
        Ok(Tunnel { url, child })
    }

    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

fn find_url(line: &str) -> Option<String> {
    let url = line[line.find("https://")?..].split([' ', '|', '"']).next()?;
    (url.ends_with(".trycloudflare.com") && !url.starts_with("https://api.")).then(|| url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_address_in_the_output() {
        let box_line = "2026-12-12T10:00:00Z INF |  https://uma-frase-de-teste.trycloudflare.com       |";
        assert_eq!(
            find_url(box_line).as_deref(),
            Some("https://uma-frase-de-teste.trycloudflare.com")
        );
        for line in [
            "INF Thank you for trying Cloudflare Tunnel. https://developers.cloudflare.com/x",
            "ERR failed to request quick Tunnel: Post \"https://api.trycloudflare.com/tunnel\": timeout",
            "INF Requesting new quick Tunnel on trycloudflare.com...",
        ] {
            assert_eq!(find_url(line), None);
        }
    }

    /// Um programa qualquer no lugar do cloudflared, para testar o ciclo de vida sem abrir túnel.
    fn shell(windows: &str, unix: &str) -> Command {
        let mut command = Command::new(if cfg!(windows) { "cmd" } else { "sh" });
        if cfg!(windows) {
            command.args(["/c", windows])
        } else {
            command.args(["-c", unix])
        };
        command
    }

    #[tokio::test]
    async fn reports_the_address_and_notices_when_the_process_ends() {
        let mut tunnel = Tunnel::spawn(shell(
            "echo https://a-b.trycloudflare.com 1>&2 & ping -n 2 127.0.0.1 >nul",
            "echo https://a-b.trycloudflare.com >&2; sleep 1",
        ))
        .await
        .unwrap();
        assert_eq!(tunnel.url.trim(), "https://a-b.trycloudflare.com");
        assert!(tunnel.is_alive());
        tokio::time::sleep(Duration::from_secs(3)).await;
        assert!(!tunnel.is_alive());
    }

    #[tokio::test]
    async fn explains_failures() {
        let failed = Tunnel::spawn(shell("echo deu ruim 1>&2", "echo deu ruim >&2"))
            .await
            .err()
            .unwrap();
        assert!(failed.contains("deu ruim"), "{failed}");
        let missing = Tunnel::open("programa-que-nao-existe", 1).await.err().unwrap();
        assert!(missing.contains("não está instalado"), "{missing}");
    }
}
