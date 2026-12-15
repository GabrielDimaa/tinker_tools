use crate::{
    Shared, lock,
    log::{Headers, lossy},
};
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    HeaderMap, Request, Response,
    body::{Body, Incoming},
    header::{CONTENT_TYPE, HeaderName, HeaderValue},
    service::service_fn,
};
use hyper_util::rt::{TokioIo, TokioTimer};
use std::{
    convert::Infallible,
    io,
    net::{Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::{Arc, Mutex},
    time::Duration,
};
use tinker_core::mock::{self, Reply};
use tokio::{net::TcpListener, task::JoinSet, time::sleep};

const MAX_BODY: usize = 5 * 1024 * 1024;
const MAX_CONNECTIONS: usize = 256;

pub async fn start(
    port: u16,
    expose: bool,
    shared: Arc<Mutex<Shared>>,
) -> Result<(u16, JoinSet<()>), String> {
    let v4 = if expose {
        Ipv4Addr::UNSPECIFIED
    } else {
        Ipv4Addr::LOCALHOST
    };
    let v6 = if expose {
        Ipv6Addr::UNSPECIFIED
    } else {
        Ipv6Addr::LOCALHOST
    };
    let listener = TcpListener::bind((v4, port)).await.map_err(|e| match e.kind() {
        io::ErrorKind::AddrInUse => format!("A porta {port} já está em uso. Escolha outra em Configurar."),
        io::ErrorKind::PermissionDenied => {
            format!("O sistema não permite usar a porta {port}. Escolha outra em Configurar.")
        }
        _ => format!("Não foi possível abrir a porta {port}: {e}"),
    })?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();

    let mut tasks = JoinSet::new();
    tasks.spawn(accept(listener, shared.clone()));
    // "localhost" pode virar ::1 no cliente. Se a máquina não tem IPv6, segue só com IPv4.
    if let Ok(listener) = TcpListener::bind(SocketAddr::from((v6, port))).await {
        tasks.spawn(accept(listener, shared));
    }
    Ok((port, tasks))
}

async fn accept(listener: TcpListener, shared: Arc<Mutex<Shared>>) {
    // Descartar este conjunto derruba as conexões abertas junto com o servidor.
    let mut connections = JoinSet::new();
    loop {
        while connections.try_join_next().is_some() {}
        if connections.len() >= MAX_CONNECTIONS {
            connections.join_next().await;
        }
        let Ok((stream, _)) = listener.accept().await else {
            sleep(Duration::from_millis(50)).await; // por exemplo, limite de arquivos abertos
            continue;
        };
        let shared = shared.clone();
        connections.spawn(async move {
            let service = service_fn(|request| handle(request, shared.clone()));
            // Um erro aqui é só a conexão que caiu; a requisição já está no log.
            let _ = hyper::server::conn::http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(Duration::from_secs(30))
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
}

/// Se o cliente desiste durante a espera, o hyper descarta a resposta e isto fecha a linha do log.
struct Pending {
    shared: Arc<Mutex<Shared>>,
    id: u64,
}

impl Drop for Pending {
    fn drop(&mut self) {
        lock(&self.shared).log.finish(self.id, None);
    }
}

async fn handle(
    request: Request<Incoming>,
    shared: Arc<Mutex<Shared>>,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let (parts, body) = request.into_parts();
    let headers = to_pairs(&parts.headers);
    let method = parts.method.to_string();
    let target = parts.uri.path_and_query().map_or("/", |p| p.as_str()).to_string();
    let on_request = {
        let shared = lock(&shared);
        shared.on_request.clone().filter(|_| shared.notify)
    };
    if let Some(on_request) = on_request {
        on_request(&method, &target);
    }

    // O tamanho declarado já basta para recusar, sem esperar o envio.
    let received = if body.size_hint().lower() > MAX_BODY as u64 {
        None
    } else {
        Some(Limited::new(body, MAX_BODY).collect().await)
    };
    let (body, too_big) = match received {
        None => (Bytes::new(), true),
        Some(Ok(body)) => (body.to_bytes(), false),
        Some(Err(e)) if e.is::<http_body_util::LengthLimitError>() => (Bytes::new(), true),
        Some(Err(_)) => {
            // O cliente caiu no meio do envio: registra, mas não gasta uma resposta da sequência.
            let log = &mut lock(&shared).log;
            let id = log.add(method, target, headers, Bytes::new(), false);
            log.finish(id, None);
            return Ok(Response::default());
        }
    };

    let (reply, params, pending) = {
        let mut shared_now = lock(&shared);
        let found = mock::find(&shared_now.rules, &method, parts.uri.path())
            .filter(|_| !too_big)
            .map(|(rule, params)| (rule.clone(), params));
        let id = shared_now.log.add(
            method.clone(),
            target,
            headers.clone(),
            body.clone(),
            found.is_some(),
        );
        let (reply, params) = match found {
            Some((rule, params)) => {
                let call = shared_now.calls.entry(rule.id).or_default();
                let index = (*call).min(rule.replies.len() - 1);
                *call += 1;
                (rule.replies[index].clone(), params)
            }
            None if too_big => (error_reply(413, "O corpo passa de 5 MB."), vec![]),
            None => (
                error_reply(404, "Nenhuma regra do MockServer atende esta rota."),
                vec![],
            ),
        };
        (
            reply,
            params,
            Pending {
                shared: shared.clone(),
                id,
            },
        )
    };

    sleep(Duration::from_millis(reply.delay_ms.into())).await;

    let request = mock::Request {
        method: &method,
        path: parts.uri.path(),
        query: parts.uri.query().unwrap_or_default(),
        headers: &headers,
        body: &body,
    };
    let response = build(&reply, &request, &params);
    let sent = (
        response.status().as_u16(),
        to_pairs(response.headers()),
        response.body().clone(),
    );
    lock(&shared).log.finish(pending.id, Some(sent));
    Ok(response.map(Full::new))
}

fn error_reply(status: u16, message: &str) -> Reply {
    let body = serde_json::json!({ "erro": message }).to_string();
    Reply {
        status,
        headers: vec![],
        body,
        delay_ms: 0,
    }
}

fn build(reply: &Reply, request: &mock::Request, params: &mock::Params) -> Response<Bytes> {
    let declared = reply
        .headers
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("content-type"))
        .map(|(_, v)| v.as_str());
    let json = declared.map_or(reply.body.trim_start().starts_with(['{', '[']), |v| {
        v.contains("json")
    });
    // 204 e 304 não podem ter corpo.
    let has_body = ![204, 304].contains(&reply.status);
    let body = if has_body {
        mock::render(&reply.body, request, params, json)
    } else {
        String::new()
    };

    let mut response = Response::new(Bytes::from(body));
    *response.status_mut() = reply.status.try_into().expect("status validado ao salvar");
    let headers = response.headers_mut();
    for (name, value) in &reply.headers {
        let value: String = mock::render(value, request, params, false)
            .chars()
            .filter(|c| !c.is_control())
            .collect();
        if let (Ok(name), Ok(value)) = (
            HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_str(&value),
        ) {
            headers.append(name, value);
        }
    }
    if declared.is_none() && has_body {
        let kind = if json {
            "application/json"
        } else {
            "text/plain; charset=utf-8"
        };
        headers.insert(CONTENT_TYPE, HeaderValue::from_static(kind));
    }
    response
}

fn to_pairs(headers: &HeaderMap) -> Headers {
    headers
        .iter()
        .map(|(n, v)| (n.to_string(), lossy(v.as_bytes())))
        .collect()
}
