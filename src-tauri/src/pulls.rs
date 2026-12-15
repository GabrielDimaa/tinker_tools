//! Pull requests pelo `gh`, que já guarda o login no cofre do sistema: o app nunca vê o token.
use crate::process::{browse, command, run, stderr};
use serde::{Deserialize, Serialize};
use std::{thread, time::Duration};

const QUERY: &str = r#"
query($merged: String!) {
  review: search(type: ISSUE, first: 50, query: "is:pr is:open archived:false draft:false review-requested:@me sort:created-asc") { ...list }
  reviewed: search(type: ISSUE, first: 50, query: "is:pr is:open archived:false draft:false reviewed-by:@me -author:@me -review-requested:@me sort:created-asc") { ...list }
  mine: search(type: ISSUE, first: 50, query: "is:pr is:open archived:false draft:false author:@me sort:updated-asc") { ...list }
  merged: search(type: ISSUE, first: 50, query: $merged) { ...list }
}
fragment list on SearchResultItemConnection {
  issueCount
  nodes { ... on PullRequest { title url number createdAt updatedAt mergedAt reviewDecision viewerLatestReview { state } additions deletions repository { name } } }
}"#;

// Páginas de 30: com mais PRs, e as revisões de cada um, o GitHub passa do tempo limite e responde 502 com mais frequência.
// shortcut: lê as 30 últimas revisões de cada PR; uma revisão sua mais antiga que isso fica de fora, o que só importa em PRs muito discutidos.
const HISTORY: &str = r#"
query($search: String!, $after: String) {
  search(type: ISSUE, first: 30, after: $after, query: $search) {
    issueCount
    pageInfo { hasNextPage endCursor }
    nodes { ... on PullRequest { title url number createdAt updatedAt mergedAt state reviewDecision additions deletions repository { name }
      reviews(last: 30) { nodes { viewerDidAuthor state submittedAt } } } }
  }
}"#;

#[derive(Deserialize)]
struct Response<T> {
    data: T,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Do usuário, criados no período.
    Opened,
    /// De outros, revisados pelo usuário e atualizados desde o início do período. A interface filtra pela data da revisão.
    Reviewed,
}

#[derive(Deserialize)]
struct Search {
    search: RawPage,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPage {
    issue_count: u32,
    page_info: PageInfo,
    nodes: Vec<Pull>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Page {
    pub total: u32,
    pub items: Vec<Pull>,
    /// Cursor da próxima página, se houver.
    pub next: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Pulls {
    /// Aguardando a revisão do usuário.
    pub review: List,
    /// Já revisados pelo usuário e sem novo pedido de revisão.
    pub reviewed: List,
    /// Do usuário, abertos.
    pub mine: List,
    /// Do usuário, com merge desde o instante pedido.
    pub merged: List,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct List {
    /// Pode passar do número de itens, que para em 50.
    #[serde(rename(deserialize = "issueCount"))]
    pub total: u32,
    #[serde(rename(deserialize = "nodes"))]
    pub items: Vec<Pull>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pull {
    pub title: String,
    pub url: String,
    pub number: u64,
    pub created_at: String,
    pub updated_at: String,
    pub merged_at: Option<String>,
    /// `APPROVED`, `CHANGES_REQUESTED`, `REVIEW_REQUIRED` ou nada, se a revisão não for obrigatória.
    pub review_decision: Option<String>,
    /// `OPEN`, `CLOSED` ou `MERGED`. Só no histórico.
    #[serde(default)]
    pub state: Option<String>,
    /// Só no histórico.
    #[serde(default)]
    pub reviews: Option<Reviews>,
    /// A última revisão do usuário neste PR.
    pub viewer_latest_review: Option<Review>,
    pub additions: u32,
    pub deletions: u32,
    pub repository: Repository,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Reviews {
    pub nodes: Vec<HistoryReview>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryReview {
    pub viewer_did_author: bool,
    pub state: String,
    pub submitted_at: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Review {
    /// `APPROVED`, `CHANGES_REQUESTED`, `COMMENTED` ou `DISMISSED`.
    pub state: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Repository {
    pub name: String,
}

/// `merged_since` é a meia-noite local, em ISO 8601.
pub fn fetch(merged_since: &str) -> Result<Pulls, String> {
    let output = gh(&[
        "api",
        "graphql",
        "-f",
        &format!("query={QUERY}"),
        "-f",
        &format!("merged=is:pr is:merged author:@me merged:>={merged_since} sort:updated-desc"),
    ])?;
    parse(&output)
}

/// Uma página dos PRs abertos ou revisados pelo usuário entre `since` e `until`, em ISO 8601.
pub fn history(kind: Kind, since: &str, until: &str, after: Option<&str>) -> Result<Page, String> {
    let search = match kind {
        Kind::Opened => format!("is:pr author:@me created:{since}..{until} sort:created-desc"),
        Kind::Reviewed => format!("is:pr reviewed-by:@me -author:@me updated:>={since} sort:updated-desc"),
    };
    let (query, search, after) = (
        format!("query={HISTORY}"),
        format!("search={search}"),
        after.map(|a| format!("after={a}")),
    );
    let mut args = vec!["api", "graphql", "-f", &query, "-f", &search];
    if let Some(after) = &after {
        args.extend(["-f", after]);
    }
    retry(|| gh(&args), thread::sleep).and_then(|output| page(&output))
}

/// Tenta de novo, até 3 vezes, quando o GitHub passa do tempo limite (502 e 504 costumam passar na segunda tentativa).
fn retry<T>(mut call: impl FnMut() -> Result<T, String>, wait: impl Fn(Duration)) -> Result<T, String> {
    let mut attempt = 1;
    loop {
        match call() {
            Err(e) if attempt < 3 && (e.contains("HTTP 502") || e.contains("HTTP 504")) => {
                wait(Duration::from_secs(attempt));
                attempt += 1;
            }
            result => return result,
        }
    }
}

fn page(json: &[u8]) -> Result<Page, String> {
    let RawPage {
        issue_count,
        page_info,
        nodes,
    } = parse::<Search>(json)?.search;
    Ok(Page {
        total: issue_count,
        items: nodes,
        next: page_info.end_cursor.filter(|_| page_info.has_next_page),
    })
}

/// Abre no navegador padrão.
pub fn open(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("O endereço do pull request é inválido.".into());
    }
    browse(url)
}

fn gh(args: &[&str]) -> Result<Vec<u8>, String> {
    let mut command = command("gh");
    command.args(args).envs([
        ("GH_PROMPT_DISABLED", "1"),
        ("GH_NO_UPDATE_NOTIFIER", "1"),
        ("NO_COLOR", "1"),
    ]);
    let output = run(command)?;
    match output.status.code() {
        Some(0) => Ok(output.stdout),
        // Código que o gh reserva para falta de login.
        Some(4) => Err("O gh não está conectado ao GitHub. Rode gh auth login no terminal.".into()),
        _ => Err(format!(
            "O GitHub não respondeu como esperado. {}",
            stderr(&output)
        )),
    }
}

fn parse<T: serde::de::DeserializeOwned>(json: &[u8]) -> Result<T, String> {
    serde_json::from_slice::<Response<T>>(json)
        .map(|r| r.data)
        .map_err(|e| format!("O GitHub respondeu em um formato inesperado: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_gh_answer() {
        let json = r#"{"data":{"review":{"issueCount":61,"nodes":[{"title":"Corrige \"x\"","url":"https://github.com/a/b/pull/7",
            "number":7,"createdAt":"2026-12-08T19:07:37Z","updatedAt":"2026-12-09T19:07:37Z","additions":436,"deletions":0,"repository":{"name":"b"}}]},
            "reviewed":{"issueCount":1,"nodes":[{"title":"z","url":"https://github.com/a/b/pull/5","number":5,"createdAt":"2026-12-08T19:07:37Z",
            "updatedAt":"2026-12-09T19:07:37Z","viewerLatestReview":{"state":"APPROVED"},"additions":1,"deletions":0,"repository":{"name":"b"}}]},
            "mine":{"issueCount":0,"nodes":[]},"merged":{"issueCount":1,"nodes":[{"title":"y","url":"https://github.com/a/b/pull/6",
            "number":6,"createdAt":"2026-12-08T19:07:37Z","updatedAt":"2026-12-09T19:07:37Z","mergedAt":"2026-12-09T19:07:37Z",
            "reviewDecision":"APPROVED","additions":436,"deletions":0,"repository":{"name":"b"}}]}}}"#;
        let pulls: Pulls = parse(json.as_bytes()).unwrap();
        assert_eq!(
            (pulls.review.total, pulls.review.items.len(), pulls.mine.total),
            (61, 1, 0)
        );
        let sent = serde_json::to_value(&pulls).unwrap();
        assert_eq!(sent["review"]["items"][0]["createdAt"], "2026-12-08T19:07:37Z");
        assert_eq!(sent["review"]["items"][0]["repository"]["name"], "b");
        assert_eq!(
            sent["review"]["items"][0]["reviewDecision"],
            serde_json::Value::Null
        );
        assert_eq!(sent["merged"]["items"][0]["reviewDecision"], "APPROVED");
        assert_eq!(sent["merged"]["items"][0]["mergedAt"], "2026-12-09T19:07:37Z");
        assert_eq!(sent["review"]["items"][0]["additions"], 436);
        assert_eq!(sent["review"]["items"][0]["deletions"], 0);
        assert_eq!(
            sent["reviewed"]["items"][0]["viewerLatestReview"]["state"],
            "APPROVED"
        );
        assert_eq!(
            sent["review"]["items"][0]["viewerLatestReview"],
            serde_json::Value::Null
        );
        assert!(parse::<Pulls>(b"{}").is_err());
    }

    #[test]
    fn reads_the_history() {
        let json = r#"{"data":{"search":{"issueCount":208,"pageInfo":{"hasNextPage":true,"endCursor":"Y3Vy"},"nodes":[{"title":"z",
            "url":"https://github.com/a/b/pull/5","number":5,"createdAt":"2026-12-08T19:07:37Z","updatedAt":"2026-12-09T19:07:37Z",
            "mergedAt":null,"state":"OPEN","reviewDecision":null,"additions":1,"deletions":0,"repository":{"name":"b"},
            "reviews":{"nodes":[{"viewerDidAuthor":true,"state":"APPROVED","submittedAt":"2026-12-09T19:07:37Z"}]}}]}}}"#;
        let sent = serde_json::to_value(page(json.as_bytes()).unwrap()).unwrap();
        assert_eq!((&sent["total"], &sent["next"]), (&208.into(), &"Y3Vy".into()));
        let last = json.replace(r#""hasNextPage":true"#, r#""hasNextPage":false"#);
        assert_eq!(page(last.as_bytes()).unwrap().next, None);
        let review = &sent["items"][0]["reviews"]["nodes"][0];
        assert_eq!(
            (
                &review["viewerDidAuthor"],
                &review["state"],
                &review["submittedAt"]
            ),
            (&true.into(), &"APPROVED".into(), &"2026-12-09T19:07:37Z".into())
        );
        assert_eq!(sent["items"][0]["state"], "OPEN");
    }

    #[test]
    fn retries_when_github_times_out() {
        let waits = std::cell::RefCell::new(vec![]);
        let wait = |d: Duration| waits.borrow_mut().push(d.as_secs());
        let mut answers = vec![
            Ok(7),
            Err("gh: HTTP 504".to_string()),
            Err("gh: HTTP 502".to_string()),
        ];
        assert_eq!(retry(|| answers.pop().unwrap(), wait), Ok(7));
        assert_eq!(*waits.borrow(), [1, 2]);

        let mut calls = 0;
        let always = retry(
            || {
                calls += 1;
                Err::<(), _>("gh: HTTP 502".to_string())
            },
            |_| {},
        );
        assert_eq!((always, calls), (Err("gh: HTTP 502".to_string()), 3));

        let mut calls = 0;
        let login = retry(
            || {
                calls += 1;
                Err::<(), _>("O gh não está conectado".to_string())
            },
            |_| {},
        );
        assert!(login.is_err() && calls == 1);
    }

    #[test]
    fn only_opens_web_addresses() {
        for url in ["--help", "http://a", "file:///c:/x", ""] {
            assert!(open(url).unwrap_err().contains("inválido"));
        }
    }
}
