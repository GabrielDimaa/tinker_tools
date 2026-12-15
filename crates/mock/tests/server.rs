//! Requisições reais, por TCP, em uma porta livre.
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use tinker_core::mock::{Reply, Rule};
use tinker_mock::{Config, MockServer};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::sleep,
};

fn reply(status: u16, body: &str) -> Reply {
    Reply {
        status,
        headers: vec![],
        body: body.into(),
        delay_ms: 0,
    }
}

fn rule(method: &str, path: &str, replies: Vec<Reply>) -> Rule {
    Rule {
        id: format!("{method} {path}"),
        method: method.into(),
        path: path.into(),
        replies,
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn file(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tinker-mock-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("mock.json")
}

async fn server(name: &str, rules: Vec<Rule>) -> (MockServer, u16) {
    let mock = MockServer::open(file(name));
    mock.save(Config {
        port: free_port(),
        rules,
        ..Config::default()
    })
    .unwrap();
    let port = mock.start().await.unwrap();
    (mock, port)
}

async fn raw(port: u16, request: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response).await;
    response
}

async fn send(port: u16, method: &str, target: &str, body: &str) -> String {
    let len = body.len();
    raw(port, &format!("{method} {target} HTTP/1.1\r\nHost: x\r\nConnection: close\r\nX-Assinatura: abc\r\nContent-Length: {len}\r\n\r\n{body}")).await
}

#[tokio::test]
async fn answers_with_templates_and_logs_everything() {
    let mut created = reply(
        201,
        r#"{"id": {{request.body.id}}, "rota": "{{request.params.loja}}"}"#,
    );
    created.headers = vec![
        ("Location".into(), "/pedidos/{{request.body.id}}".into()),
        ("Set-Cookie".into(), "a=1".into()),
        ("Set-Cookie".into(), "b={{request.query.x}}".into()),
    ];
    let (mock, port) = server("templates", vec![rule("POST", "/:loja/pedidos", vec![created])]).await;

    // %0D%0A na query não pode criar um header novo.
    let response = send(
        port,
        "POST",
        "/centro/pedidos?x=1%0D%0AX-Falso:1",
        r#"{"id": 42}"#,
    )
    .await;
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 201"), "{head}");
    assert!(
        head.contains("location: /pedidos/42") && head.contains("content-type: application/json"),
        "{head}"
    );
    assert!(
        head.contains("set-cookie: a=1\r\nset-cookie: b=1X-Falso:1"),
        "{head}"
    );
    assert_eq!(body, r#"{"id": 42, "rota": "centro"}"#);

    let missing = send(port, "GET", "/nada", "").await;
    assert!(missing.starts_with("HTTP/1.1 404") && missing.contains("Nenhuma regra"));

    let log = mock.status().requests;
    assert_eq!(
        (log[0].status, log[0].matched, log[0].target.as_str()),
        (Some(404), false, "/nada")
    );
    assert_eq!((log[1].status, log[1].matched), (Some(201), true));
    let detail = mock.request(log[1].id).unwrap();
    assert_eq!(detail.body, r#"{"id": 42}"#);
    assert!(detail.headers.contains(&("x-assinatura".into(), "abc".into())));
    assert!(detail.reply_body.contains("centro"));
    mock.clear();
    assert!(mock.status().requests.is_empty() && mock.request(log[1].id).is_err());
}

#[tokio::test]
async fn sequences_advance_stay_on_the_last_and_restart() {
    let (mock, port) = server(
        "sequencia",
        vec![rule("ANY", "/*", vec![reply(500, ""), reply(200, "ok")])],
    )
    .await;
    let status = async || send(port, "GET", "/x", "").await[9..12].to_string();
    assert_eq!(
        [status().await, status().await, status().await],
        ["500", "200", "200"]
    );
    mock.restart_sequences();
    assert_eq!(status().await, "500");
}

#[tokio::test]
async fn waits_and_records_clients_that_give_up() {
    let mut slow = reply(200, "ok");
    slow.delay_ms = 400;
    let (mock, port) = server("espera", vec![rule("GET", "/", vec![slow])]).await;
    let started = Instant::now();
    assert!(send(port, "GET", "/", "").await.ends_with("ok"));
    assert!(started.elapsed() >= Duration::from_millis(400));

    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n")
        .await
        .unwrap();
    sleep(Duration::from_millis(100)).await;
    let waiting = mock.status().requests.remove(0);
    assert_eq!((waiting.status, waiting.duration_ms), (None, None));
    drop(stream);
    sleep(Duration::from_millis(150)).await;
    let gave_up = mock.status().requests.remove(0);
    assert!(
        gave_up.status.is_none() && gave_up.duration_ms.is_some_and(|ms| ms < 400),
        "{gave_up:?}"
    );
}

#[tokio::test]
async fn stop_frees_the_port_and_drops_connections() {
    let mut slow = reply(200, "ok");
    slow.delay_ms = 5000;
    let (mock, port) = server("parar", vec![rule("GET", "/", vec![slow])]).await;
    let pending = tokio::spawn(async move { send(port, "GET", "/", "").await });
    sleep(Duration::from_millis(100)).await;
    mock.stop();
    let dropped = tokio::time::timeout(Duration::from_secs(1), pending)
        .await
        .expect("a conexão ficou aberta")
        .unwrap();
    assert!(dropped.is_empty());
    assert!(mock.status().port.is_none() && mock.status().requests[0].duration_ms.is_some());
    assert_eq!(mock.start().await.unwrap(), port);
}

#[tokio::test]
async fn busy_port_and_huge_body_are_explained() {
    let (_mock, port) = server("ocupada", vec![rule("ANY", "/*", vec![reply(200, "")])]).await;
    let other = MockServer::open(file("ocupada-2"));
    other
        .save(Config {
            port,
            ..Config::default()
        })
        .unwrap();
    assert!(other.start().await.unwrap_err().contains("já está em uso"));

    let huge = "a".repeat(5 * 1024 * 1024 + 1);
    let head = format!(
        "POST / HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        huge.len()
    );
    assert!(raw(port, &head).await.starts_with("HTTP/1.1 413"));
}

#[tokio::test]
async fn localhost_works_over_ipv6_and_only_locally() {
    let (_mock, port) = server("ipv6", vec![]).await;
    if std::net::TcpListener::bind("[::1]:0").is_ok() {
        assert!(TcpStream::connect(("::1", port)).await.is_ok());
    }
    // Um endereço da rede desta máquina não pode responder sem a opção ligada.
    let probe = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
    if probe.connect("192.0.2.1:9").is_ok() {
        let lan = probe.local_addr().unwrap().ip();
        let attempt = tokio::time::timeout(Duration::from_secs(3), TcpStream::connect((lan, port))).await;
        assert!(
            lan.is_loopback() || !matches!(attempt, Ok(Ok(_))),
            "aberto em {lan}"
        );
    }
}

#[tokio::test]
async fn resends_the_same_bytes_to_another_address() {
    let echo = reply(
        202,
        "{{request.method}} {{request.headers.x-assinatura}} {{request.headers.host}} {{request.body}}",
    );
    let (target, target_port) = server("destino", vec![rule("ANY", "/*", vec![echo])]).await;
    let (mock, port) = server("origem", vec![]).await;
    send(port, "PUT", "/webhook?a=1", "corpo  com   espaços").await;
    let id = mock.status().requests[0].id;

    let sent = mock
        .resend(id, &format!("http://localhost:{target_port}/hook?b=2"))
        .await
        .unwrap();
    assert_eq!(sent.status, 202);
    assert_eq!(
        sent.body,
        format!("PUT abc localhost:{target_port} corpo  com   espaços")
    );
    assert_eq!(target.status().requests[0].target, "/hook?b=2");

    let only_v4 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://localhost:{}/", only_v4.local_addr().unwrap().port());
    let started = Instant::now();
    let (_, accepted) = tokio::join!(
        tokio::time::timeout(Duration::from_secs(4), mock.resend(id, &url)),
        async {
            drop(only_v4.accept().await.unwrap());
            started.elapsed()
        }
    );
    assert!(accepted < Duration::from_secs(1), "{accepted:?}");

    let error = async |url: &str| mock.resend(id, url).await.unwrap_err();
    assert!(error("https://exemplo.com").await.contains("http://"));
    assert!(error("http://u:s@localhost/").await.contains("senha"));
    assert!(error("oi").await.contains("http://"));
    assert!(
        error(&format!("http://127.0.0.1:{}/", free_port()))
            .await
            .contains("conectar")
    );
    assert!(mock.resend(999, "http://localhost/").await.is_err());
}

#[test]
fn config_survives_reopening_and_is_never_overwritten_when_broken() {
    let path = file("config");
    let mock = MockServer::open(path.clone());
    assert_eq!(mock.config().unwrap().port, 4010);
    let rules = vec![rule("GET", "/ação", vec![reply(200, "é")])];
    mock.save(Config {
        port: 5050,
        rules: rules.clone(),
        ..Config::default()
    })
    .unwrap();
    assert_eq!(
        MockServer::open(path.clone()).config().unwrap().rules[0].path,
        "/ação"
    );

    for header in ["Content-Length", "com espaço", ""] {
        let mut bad = rules.clone();
        bad[0].replies[0].headers = vec![(header.into(), "1".into())];
        assert!(
            mock.save(Config {
                rules: bad,
                ..Config::default()
            })
            .is_err(),
            "{header}"
        );
    }
    assert!(
        mock.save(Config {
            public_url: "javascript:alert(1)".into(),
            ..Config::default()
        })
        .is_err()
    );

    std::fs::write(&path, "{quebrado").unwrap();
    let broken = MockServer::open(path.clone());
    assert!(broken.config().unwrap_err().contains("mock.json"));
    assert!(broken.save(Config::default()).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{quebrado");
}

#[tokio::test]
async fn tells_who_listens_about_each_request() {
    let (mock, port) = server("aviso", vec![]).await;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    mock.on_request(move |method, target| {
        let _ = tx.send(format!("{method} {target}"));
    });
    send(port, "DELETE", "/itens/1?x=2", "").await;
    assert_eq!(rx.recv().await.unwrap(), "DELETE /itens/1?x=2");

    mock.save(Config {
        port,
        notify: false,
        ..Config::default()
    })
    .unwrap();
    send(port, "GET", "/calado", "").await;
    assert!(rx.try_recv().is_err());
}
