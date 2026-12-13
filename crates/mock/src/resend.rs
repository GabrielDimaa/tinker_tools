use crate::log::{Entry, lossy};
use http_body_util::{BodyExt, Full, Limited};
use hyper::{Request, Uri, client::conn::http1, header::HOST};
use hyper_util::rt::TokioIo;
use serde::Serialize;
use std::{
    io,
    time::{Duration, Instant},
};
use tokio::{
    net::{TcpStream, lookup_host},
    task::JoinSet,
    time::timeout,
};

const TIMEOUT: Duration = Duration::from_secs(30);
const MAX_BODY: usize = 5 * 1024 * 1024;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Resent {
    pub status: u16,
    pub duration_ms: u64,
    pub body: String,
}

/// Valem só entre os dois lados da conexão original, ou são recalculados. `accept-encoding` sai para a
/// resposta voltar legível.
const SKIPPED: [&str; 10] = [
    "host",
    "content-length",
    "connection",
    "keep-alive",
    "proxy-connection",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
    "accept-encoding",
];

/// Tenta todos os endereços ao mesmo tempo: no Windows, esperar a recusa do ::1 de "localhost" custa 2 segundos.
async fn connect(host: &str, port: u16) -> io::Result<TcpStream> {
    let mut attempts: JoinSet<_> = lookup_host((host, port)).await?.map(TcpStream::connect).collect();
    let mut result = Err(io::ErrorKind::NotFound.into());
    while let Some(Ok(attempt)) = attempts.join_next().await {
        result = attempt;
        if result.is_ok() {
            break;
        }
    }
    result
}

/// shortcut: só http://, porque HTTPS exigiria embutir uma pilha TLS; incluir se alguém reenviar para fora da máquina.
pub async fn send(entry: &Entry, url: &str) -> Result<Resent, String> {
    let uri: Uri = url.trim().parse().map_err(|_| "O endereço é inválido.")?;
    let authority = uri.authority().ok_or("O endereço deve começar com http://.")?;
    if uri.scheme_str() != Some("http") {
        return Err("O reenvio só aceita endereços http://.".into());
    }
    if authority.as_str().contains('@') {
        return Err("O endereço não pode ter usuário e senha.".into());
    }

    let mut request = Request::builder()
        .method(entry.method.as_str())
        .uri(uri.path_and_query().map_or("/", |p| p.as_str()))
        .header(HOST, authority.as_str());
    for (name, value) in entry
        .headers
        .iter()
        .filter(|(n, _)| !SKIPPED.contains(&n.as_str()))
    {
        request = request.header(name, value);
    }
    let request = request
        .body(Full::new(entry.body.clone()))
        .map_err(|_| "A requisição não pode ser reenviada.")?;

    let host = authority.host().trim_matches(['[', ']']);
    let port = authority.port_u16().unwrap_or(80);
    let started = Instant::now();
    let exchange = async {
        let stream = connect(host, port)
            .await
            .map_err(|e| format!("Não foi possível conectar a {authority}: {e}"))?;
        let failed = |e: hyper::Error| format!("A conexão com {authority} falhou: {e}");
        let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await.map_err(failed)?;
        let exchange = async {
            let response = sender.send_request(request).await.map_err(failed)?;
            let status = response.status().as_u16();
            let body = match Limited::new(response.into_body(), MAX_BODY).collect().await {
                Ok(body) => lossy(&body.to_bytes()),
                Err(e) => format!("(o corpo não pôde ser lido: {e})"),
            };
            Ok::<_, String>((status, body))
        };
        tokio::pin!(connection, exchange);
        tokio::select! {
            result = &mut exchange => result,
            // A conexão pode terminar antes de o corpo ser entregue a quem lê.
            _ = &mut connection => exchange.await,
        }
    };
    let (status, body) = timeout(TIMEOUT, exchange)
        .await
        .map_err(|_| format!("{authority} não respondeu em 30 segundos."))??;
    Ok(Resent {
        status,
        duration_ms: started.elapsed().as_millis() as u64,
        body,
    })
}
