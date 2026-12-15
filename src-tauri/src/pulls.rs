//! Pull requests pelo `gh`, que já guarda o login no cofre do sistema: o app nunca vê o token.
use crate::process::{browse, command, run, stderr};
use serde::{Deserialize, Serialize};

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

#[derive(Deserialize)]
struct Response {
    data: Pulls,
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
    /// A última revisão do usuário neste PR.
    pub viewer_latest_review: Option<Review>,
    pub additions: u32,
    pub deletions: u32,
    pub repository: Repository,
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

fn parse(json: &[u8]) -> Result<Pulls, String> {
    serde_json::from_slice::<Response>(json)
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
        let pulls = parse(json.as_bytes()).unwrap();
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
        assert!(parse(b"{}").is_err());
    }

    #[test]
    fn only_opens_web_addresses() {
        for url in ["--help", "http://a", "file:///c:/x", ""] {
            assert!(open(url).unwrap_err().contains("inválido"));
        }
    }
}
