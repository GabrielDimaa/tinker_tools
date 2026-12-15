//! MockServer: servidor HTTP com regras, log em memória, reenvio e túnel.
//!
//! O log nunca vai para o disco, porque as requisições recebidas podem trazer tokens.
mod file;
mod log;
mod resend;
mod server;
mod tunnel;

pub use log::{Detail, Summary};
pub use resend::Resent;

use hyper::header::{HeaderName, HeaderValue};
use log::Log;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard},
};
use tinker_core::mock::Rule;
use tokio::task::JoinSet;
use tunnel::Tunnel;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub port: u16,
    /// Aceita conexões de fora desta máquina.
    pub expose: bool,
    /// Endereço de um túnel que o usuário já tem; só para exibir e copiar.
    pub public_url: String,
    /// Notificação do sistema a cada requisição, com a janela fora da tela.
    pub notify: bool,
    pub rules: Vec<Rule>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            port: 4010,
            expose: false,
            public_url: String::new(),
            notify: true,
            rules: Vec::new(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// Porta em uso; vazia com o servidor parado.
    pub port: Option<u16>,
    pub tunnel_url: Option<String>,
    /// Da mais nova para a mais antiga.
    pub requests: Vec<Summary>,
}

/// O que as requisições em andamento compartilham com a interface.
#[derive(Default)]
struct Shared {
    rules: Vec<Rule>,
    /// Quantas vezes cada regra já respondeu, para as respostas em sequência.
    calls: HashMap<String, usize>,
    log: Log,
    notify: bool,
    on_request: Option<OnRequest>,
}

/// Recebe o método e o alvo (caminho com a query) de cada requisição.
type OnRequest = Arc<dyn Fn(&str, &str) + Send + Sync>;

struct Running {
    port: u16,
    /// Descartar encerra o servidor e todas as conexões.
    _tasks: JoinSet<()>,
    tunnel: Option<Tunnel>,
}

pub struct MockServer {
    file: PathBuf,
    /// Erro quando o arquivo existe mas não pôde ser lido: nada é salvo por cima dele.
    config: Mutex<Result<Config, String>>,
    shared: Arc<Mutex<Shared>>,
    running: Mutex<Option<Running>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl MockServer {
    pub fn open(file: PathBuf) -> Self {
        let config = file::load(&file)
            .and_then(|c: Config| validate(&c).map(|()| c).map_err(|e| file::unreadable(&file, e)));
        let rules = config.as_ref().map_or(Vec::new(), |c| c.rules.clone());
        let shared = Shared {
            rules,
            notify: config.as_ref().map_or(true, |c| c.notify),
            ..Shared::default()
        };
        MockServer {
            file,
            config: Mutex::new(config),
            shared: Arc::new(Mutex::new(shared)),
            running: Mutex::default(),
        }
    }

    /// Chamado a cada requisição recebida, antes da resposta, se a configuração pedir notificação.
    pub fn on_request(&self, f: impl Fn(&str, &str) + Send + Sync + 'static) {
        lock(&self.shared).on_request = Some(Arc::new(f));
    }

    pub fn config(&self) -> Result<Config, String> {
        lock(&self.config).clone()
    }

    /// Grava e aplica na hora. Porta e exposição só mudam na próxima vez que o servidor iniciar.
    pub fn save(&self, new: Config) -> Result<(), String> {
        validate(&new)?;
        let mut config = lock(&self.config);
        config.as_ref().map_err(Clone::clone)?;
        file::save(&self.file, &new)?;

        let mut shared = lock(&self.shared);
        shared.rules = new.rules.clone();
        shared.notify = new.notify;
        shared.calls.clear();
        *config = Ok(new);
        Ok(())
    }

    pub async fn start(&self) -> Result<u16, String> {
        let config = self.config()?;
        if let Some(running) = &*lock(&self.running) {
            return Ok(running.port);
        }
        let (port, tasks) = server::start(config.port, config.expose, self.shared.clone()).await?;
        lock(&self.shared).calls.clear();
        *lock(&self.running) = Some(Running {
            port,
            _tasks: tasks,
            tunnel: None,
        });
        Ok(port)
    }

    /// Encerra o servidor e o túnel.
    pub fn stop(&self) {
        *lock(&self.running) = None;
        lock(&self.shared).log.abandon_pending();
    }

    pub fn status(&self) -> Status {
        let mut running = lock(&self.running);
        if let Some(r) = running.as_mut() {
            // O cloudflared pode cair sozinho.
            r.tunnel.take_if(|t| !t.is_alive());
        }
        Status {
            port: running.as_ref().map(|r| r.port),
            tunnel_url: running
                .as_ref()
                .and_then(|r| r.tunnel.as_ref())
                .map(|t| t.url.clone()),
            requests: lock(&self.shared).log.summaries(),
        }
    }

    pub fn request(&self, id: u64) -> Result<Detail, String> {
        lock(&self.shared).log.get(id).map(Detail::from).ok_or_else(gone)
    }

    pub fn clear(&self) {
        lock(&self.shared).log.clear();
    }

    /// Volta as respostas em sequência para a primeira.
    pub fn restart_sequences(&self) {
        lock(&self.shared).calls.clear();
    }

    /// Repete a requisição guardada em outro endereço.
    pub async fn resend(&self, id: u64, url: &str) -> Result<Resent, String> {
        let entry = lock(&self.shared).log.get(id).cloned().ok_or_else(gone)?;
        resend::send(&entry, url).await
    }

    /// Cria um endereço público temporário com o cloudflared.
    pub async fn open_tunnel(&self) -> Result<String, String> {
        let current = || lock(&self.running).as_ref().map(|r| r.port);
        let port = current().ok_or("Inicie o servidor antes de criar a URL pública.")?;
        let tunnel = Tunnel::open("cloudflared", port).await?;
        let url = tunnel.url.clone();
        match &mut *lock(&self.running) {
            Some(r) if r.port == port => r.tunnel = Some(tunnel),
            _ => return Err("O servidor parou antes de a URL pública ficar pronta.".into()),
        }
        Ok(url)
    }

    pub fn close_tunnel(&self) {
        if let Some(r) = &mut *lock(&self.running) {
            r.tunnel = None;
        }
    }
}

fn gone() -> String {
    "Esta requisição já saiu do log.".into()
}

fn validate(config: &Config) -> Result<(), String> {
    if config.port == 0 {
        return Err("A porta deve ficar entre 1 e 65535.".into());
    }
    let url = &config.public_url;
    if !url.is_empty() && !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("A URL pública deve começar com https:// ou http://.".into());
    }
    for rule in &config.rules {
        rule.validate()?;
        for (name, value) in rule.replies.iter().flat_map(|r| &r.headers) {
            if HeaderName::from_bytes(name.as_bytes()).is_err() || HeaderValue::from_str(value).is_err() {
                return Err(format!(
                    "Regra {} {}: o header \"{name}\" é inválido.",
                    rule.method, rule.path
                ));
            }
            if ["content-length", "transfer-encoding", "connection"].contains(&name.to_lowercase().as_str()) {
                return Err(format!(
                    "O header {name} é calculado pelo servidor e não pode ser definido."
                ));
            }
        }
    }
    Ok(())
}
