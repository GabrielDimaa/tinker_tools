//! Regras do MockServer: qual responde a uma requisição e como os templates são preenchidos.
use crate::date;
use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Rule {
    pub id: String,
    /// Verbo HTTP em maiúsculas, ou "ANY".
    pub method: String,
    /// `:nome` aceita um trecho; `*` no fim aceita o resto.
    pub path: String,
    /// Respostas em sequência; a última se repete.
    pub replies: Vec<Reply>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub delay_ms: u32,
}

pub struct Request<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub query: &'a str,
    pub headers: &'a [(String, String)],
    pub body: &'a [u8],
}

pub type Params = Vec<(String, String)>;

const MAX_DELAY_MS: u32 = 10 * 60 * 1000;

impl Rule {
    pub fn validate(&self) -> Result<(), String> {
        let fail = |message: &str| Err(format!("Regra {} {}: {message}", self.method, self.path));
        if self.method.is_empty() || !self.method.bytes().all(|b| b.is_ascii_uppercase()) {
            return fail("o método é inválido.");
        }
        if !self.path.starts_with('/')
            || self.path.contains(['?', '#'])
            || self.path.contains(char::is_whitespace)
        {
            return fail("a rota deve começar com / e não pode ter espaço, ? ou #.");
        }
        let parts = segments(&self.path);
        if parts.iter().rev().skip(1).any(|s| *s == "*") {
            return fail("o * só pode ficar no fim da rota.");
        }
        if self.replies.is_empty() {
            return fail("falta a resposta.");
        }
        for reply in &self.replies {
            if !(200..=599).contains(&reply.status) {
                return fail("o status deve ficar entre 200 e 599.");
            }
            if reply.delay_ms > MAX_DELAY_MS {
                return fail("a espera máxima é de 10 minutos.");
            }
        }
        Ok(())
    }
}

/// A regra mais específica vence: trecho fixo, depois `:nome`, depois `*`. No empate, a primeira da lista.
pub fn find<'a>(rules: &'a [Rule], method: &str, path: &str) -> Option<(&'a Rule, Params)> {
    rules
        .iter()
        .rev() // max_by_key fica com o último empate
        .filter(|r| r.method == method || r.method == "ANY")
        .filter_map(|r| {
            match_path(&r.path, path).map(|(score, params)| ((score, r.method != "ANY"), r, params))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, rule, params)| (rule, params))
}

fn segments(path: &str) -> Vec<&str> {
    path.trim_matches('/').split('/').collect()
}

fn match_path(pattern: &str, path: &str) -> Option<(Vec<u8>, Params)> {
    const WILDCARD: u8 = 0;
    const PARAM: u8 = 1;
    const LITERAL: u8 = 2;
    const END: u8 = 3;

    let (mut score, mut params) = (Vec::new(), Params::new());
    let mut actual = segments(path).into_iter();
    for expected in segments(pattern) {
        if expected == "*" {
            score.push(WILDCARD);
            return Some((score, params));
        }
        let value = percent_decode_str(actual.next()?)
            .decode_utf8_lossy()
            .into_owned();
        match expected.strip_prefix(':') {
            Some(_) if value.is_empty() => return None,
            Some(name) => {
                score.push(PARAM);
                params.push((name.into(), value));
            }
            None if expected == value => score.push(LITERAL),
            None => return None,
        }
    }
    score.push(END);
    actual.next().is_none().then_some((score, params))
}

/// Troca `{{chave}}` pelo valor. Chave sem valor fica como está, para o erro aparecer na resposta.
/// Em JSON, textos são escapados para não quebrar as aspas escritas no template.
pub fn render(template: &str, request: &Request, params: &Params, json: bool) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        let Some(len) = rest[start..].find("}}") else {
            break;
        };
        let (end, placeholder) = (start + len + 2, &rest[start..start + len + 2]);
        out.push_str(&rest[..start]);
        match resolve(placeholder[2..len].trim(), request, params) {
            Some(Found::Text(text)) if json => {
                let quoted = serde_json::Value::from(text).to_string();
                out.push_str(&quoted[1..quoted.len() - 1]);
            }
            Some(Found::Text(text) | Found::Json(text)) => out.push_str(&text),
            None => out.push_str(placeholder),
        }
        rest = &rest[end..];
    }
    out + rest
}

enum Found {
    Text(String),
    /// Número, objeto, lista, booleano ou nulo, do jeito que veio.
    Json(String),
}

fn resolve(key: &str, request: &Request, params: &Params) -> Option<Found> {
    let text = |s: &str| Some(Found::Text(s.into()));
    let key = match key {
        "uuid" => return Some(Found::Text(uuid::Uuid::new_v4().to_string())),
        "now" => return Some(Found::Text(date::now_iso())),
        _ => key.strip_prefix("request.")?,
    };
    let (group, name) = key.split_once('.').unwrap_or((key, ""));
    match (group, name) {
        ("method", "") => text(request.method),
        ("path", "") => text(request.path),
        ("body", _) => {
            let body = std::str::from_utf8(request.body).ok()?.trim();
            if name.is_empty() {
                let is_json = serde_json::from_str::<&RawValue>(body).is_ok();
                return Some(if is_json {
                    Found::Json(body.into())
                } else {
                    Found::Text(body.into())
                });
            }
            json_value(body, name)
        }
        ("params", _) => params.iter().find(|(n, _)| n == name).and_then(|(_, v)| text(v)),
        ("headers", _) => request
            .headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .and_then(|(_, v)| text(v)),
        ("query", _) => form_urlencoded::parse(request.query.as_bytes())
            .find(|(n, _)| n == name)
            .and_then(|(_, v)| text(&v)),
        _ => None,
    }
}

/// Desce por `a.b.0` sem converter os números, para não arredondar ids grandes nem `149.90`.
fn json_value(body: &str, path: &str) -> Option<Found> {
    let mut raw: &str = serde_json::from_str::<&RawValue>(body).ok()?.get();
    for key in path.split('.') {
        raw = if raw.starts_with('[') {
            serde_json::from_str::<Vec<&RawValue>>(raw)
                .ok()?
                .get(key.parse::<usize>().ok()?)?
                .get()
        } else {
            serde_json::from_str::<HashMap<String, &RawValue>>(raw)
                .ok()?
                .get(key)?
                .get()
        };
    }
    Some(if raw.starts_with('"') {
        Found::Text(serde_json::from_str(raw).ok()?)
    } else {
        Found::Json(raw.into())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(method: &str, path: &str) -> Rule {
        let reply = Reply {
            status: 200,
            headers: vec![],
            body: String::new(),
            delay_ms: 0,
        };
        Rule {
            id: format!("{method} {path}"),
            method: method.into(),
            path: path.into(),
            replies: vec![reply],
        }
    }

    #[test]
    fn the_most_specific_rule_wins_in_any_order() {
        let mut rules = vec![
            rule("ANY", "/*"),
            rule("GET", "/clientes/*"),
            rule("GET", "/clientes/:id"),
            rule("ANY", "/clientes/novo"),
            rule("GET", "/clientes/novo"),
            rule("GET", "/clientes"),
            rule("GET", "/clientes/:id/notas"),
        ];
        for _ in 0..2 {
            let id = |method, path| find(&rules, method, path).map(|(r, _)| r.id.as_str());
            assert_eq!(id("GET", "/clientes/novo"), Some("GET /clientes/novo"));
            assert_eq!(id("PUT", "/clientes/novo"), Some("ANY /clientes/novo"));
            assert_eq!(id("GET", "/clientes/42"), Some("GET /clientes/:id"));
            assert_eq!(id("GET", "/clientes/42/notas"), Some("GET /clientes/:id/notas"));
            assert_eq!(id("GET", "/clientes/42/x"), Some("GET /clientes/*"));
            assert_eq!(id("GET", "/clientes"), Some("GET /clientes"));
            assert_eq!(id("GET", "/clientes/"), Some("GET /clientes"));
            assert_eq!(id("DELETE", "/"), Some("ANY /*"));
            rules.reverse();
        }
        assert!(find(&rules[1..2], "DELETE", "/clientes/1").is_none());
    }

    #[test]
    fn ties_go_to_the_first_rule() {
        let rules = [rule("GET", "/a/:x"), rule("GET", "/a/:y")];
        assert_eq!(
            find(&rules, "GET", "/a/1").unwrap().1,
            [("x".to_string(), "1".to_string())]
        );
    }

    #[test]
    fn path_values_are_decoded() {
        let rules = [rule("GET", "/ação/:nome")];
        let (_, params) = find(&rules, "GET", "/a%C3%A7%C3%A3o/Ana%20L%2Fima").unwrap();
        assert_eq!(params[0].1, "Ana L/ima");
    }

    #[test]
    fn rejects_rules_that_cannot_work() {
        assert!(rule("GET", "/a/:b/*").validate().is_ok());
        for (method, path) in [
            ("GET", "a"),
            ("GET", "/a?b=1"),
            ("GET", "/*/a"),
            ("GET", "/a b"),
            ("get", "/"),
            ("", "/"),
        ] {
            assert!(rule(method, path).validate().is_err(), "{method} {path}");
        }
        for (status, delay_ms) in [(99, 0), (101, 0), (600, 0), (200, MAX_DELAY_MS + 1)] {
            let mut r = rule("GET", "/");
            r.replies[0].status = status;
            r.replies[0].delay_ms = delay_ms;
            assert!(r.validate().is_err(), "{status} {delay_ms}");
        }
    }

    fn render_with(template: &str, body: &str, json: bool) -> String {
        let headers = [("X-Origem".to_string(), "loja \"1\"".to_string())];
        let request = Request {
            method: "POST",
            path: "/pedidos/7",
            query: "pagina=2&nome=Ana+Lima",
            headers: &headers,
            body: body.as_bytes(),
        };
        render(template, &request, &vec![("id".into(), "7".into())], json)
    }

    #[test]
    fn fills_templates_from_the_request() {
        let body =
            r#"{"id": 12345678901234567890123, "valor": 149.90, "cliente": {"nomes": ["Ana \"A\"", "B"]}}"#;
        assert_eq!(
            render_with("{{request.body.id}} {{ request.body.valor }}", body, true),
            "12345678901234567890123 149.90"
        );
        assert_eq!(
            render_with(r#"{"n":"{{request.body.cliente.nomes.0}}"}"#, body, true),
            r#"{"n":"Ana \"A\""}"#
        );
        assert_eq!(
            render_with("{{request.body.cliente.nomes.0}}", body, false),
            "Ana \"A\""
        );
        assert_eq!(
            render_with("{{request.body.cliente}}", body, true),
            r#"{"nomes": ["Ana \"A\"", "B"]}"#
        );
        assert_eq!(
            render_with(
                "{{request.method}} {{request.path}} {{request.params.id}} {{request.query.nome}}",
                "",
                false
            ),
            "POST /pedidos/7 7 Ana Lima"
        );
        assert_eq!(
            render_with("{{request.headers.x-origem}}", "", true),
            r#"loja \"1\""#
        );
        assert_eq!(render_with("{{request.body}}", "oi", false), "oi");
    }

    #[test]
    fn generated_values_change_and_have_the_right_shape() {
        let uuids = render_with("{{uuid}} {{uuid}}", "", true);
        let (a, b) = uuids.split_once(' ').unwrap();
        assert!(a != b && a.len() == 36);
        let now = render_with("{{now}}", "", true);
        assert!(now.len() == 24 && now.ends_with('Z'), "{now}");
    }

    #[test]
    fn unknown_or_broken_placeholders_stay_visible() {
        for template in [
            "{{request.body.nada}}",
            "{{oi}}",
            "{{",
            "a }} b {{uuid",
            "{{}}",
            "{{request.params.x}}",
            "{{ção}}",
        ] {
            assert_eq!(render_with(template, r#"{"id":1}"#, true), template);
        }
        assert_eq!(
            render_with("{{request.body.id}}", "não é json", true),
            "{{request.body.id}}"
        );
    }

    /// Um valor recebido com `{{...}}` não pode virar template.
    #[test]
    fn values_are_not_rendered_again() {
        assert_eq!(
            render_with("{{request.body.a}}", r#"{"a":"{{request.path}}"}"#, false),
            "{{request.path}}"
        );
    }
}
