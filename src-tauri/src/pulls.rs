//! Pull requests pelo `gh`, que já guarda o login no cofre do sistema: o app nunca vê o token.
use crate::process::{command, run, stderr};
use serde::{Deserialize, Serialize};

const QUERY: &str = r#"
query {
  review: search(type: ISSUE, first: 50, query: "is:pr is:open archived:false draft:false review-requested:@me sort:created-asc") { ...list }
  mine: search(type: ISSUE, first: 50, query: "is:pr is:open archived:false draft:false review:none author:@me sort:updated-asc") { ...list }
}
fragment list on SearchResultItemConnection {
  issueCount
  nodes { ... on PullRequest { title url number createdAt updatedAt repository { name } } }
}"#;

#[derive(Deserialize)]
struct Response {
    data: Pulls,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Pulls {
    /// Aguardando a revisão do usuário.
    pub review: List,
    /// Do usuário, ainda sem revisão.
    pub mine: List,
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
    pub repository: Repository,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Repository {
    pub name: String,
}

pub fn fetch() -> Result<Pulls, String> {
    let output = gh(&["api", "graphql", "-f", &format!("query={QUERY}")])?;
    parse(&output)
}

/// Abre no navegador padrão.
pub fn open(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("O endereço do pull request é inválido.".into());
    }
    gh(&["pr", "view", "--web", "--", url]).map(drop)
}

pub fn gh(args: &[&str]) -> Result<Vec<u8>, String> {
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
            "number":7,"createdAt":"2026-12-08T19:07:37Z","updatedAt":"2026-12-09T19:07:37Z","repository":{"name":"b"}}]},
            "mine":{"issueCount":0,"nodes":[]}}}"#;
        let pulls = parse(json.as_bytes()).unwrap();
        assert_eq!(
            (pulls.review.total, pulls.review.items.len(), pulls.mine.total),
            (61, 1, 0)
        );
        let sent = serde_json::to_value(&pulls).unwrap();
        assert_eq!(sent["review"]["items"][0]["createdAt"], "2026-12-08T19:07:37Z");
        assert_eq!(sent["review"]["items"][0]["repository"]["name"], "b");
        assert!(parse(b"{}").is_err());
    }

    #[test]
    fn only_opens_web_addresses() {
        for url in ["--help", "http://a", "file:///c:/x", ""] {
            assert!(open(url).unwrap_err().contains("inválido"));
        }
    }
}
