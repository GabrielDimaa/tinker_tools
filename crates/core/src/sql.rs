use serde::Deserialize;
use sqlformat::{FormatOptions, QueryParams};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Dialect {
    Generic,
    PostgreSql,
    SqlServer,
}

pub fn format(input: &str, dialect: Dialect) -> Result<String, String> {
    let options = FormatOptions {
        dialect: match dialect {
            Dialect::Generic => sqlformat::Dialect::Generic,
            Dialect::PostgreSql => sqlformat::Dialect::PostgreSql,
            Dialect::SqlServer => sqlformat::Dialect::SQLServer,
        },
        ..Default::default()
    };
    let out = sqlformat::format(input, &QueryParams::None, &options);

    // O formatador só pode mexer em espaços fora de aspas e colchetes; se mudou mais, é melhor recusar.
    let symbols = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let code = |s: &str| {
        Ok::<_, String>(
            tokens(s, dialect)?
                .into_iter()
                .map(|(_, t)| t)
                .collect::<String>(),
        )
    };
    if symbols(input) != symbols(&out) || code(input)? != code(&out)? {
        return Err("O formatador mudaria o conteúdo deste SQL. Tente outro dialeto.".into());
    }
    Ok(out)
}

/// Remove comentários e espaços sobrando, sem tocar em textos e identificadores entre aspas.
pub fn minify(input: &str, dialect: Dialect) -> Result<String, String> {
    let mut out = String::with_capacity(input.len());
    for (space, token) in tokens(input, dialect)? {
        if space && !out.is_empty() {
            out.push(' ');
        }
        out.push_str(token);
    }
    Ok(out)
}

/// Pedaços do SQL sem comentários, cada um com a indicação de que havia espaço antes dele.
// shortcut: aspas seguem o SQL padrão, não o escape com \ do MySQL; tratar ao incluir o dialeto MySQL.
fn tokens(input: &str, dialect: Dialect) -> Result<Vec<(bool, &str)>, String> {
    let mut out: Vec<(bool, &str)> = Vec::new();
    let mut rest = input;
    let mut space = false;
    let mut line_start = true;

    while let Some(c) = rest.chars().next() {
        // Comentário do MySQL; `#tmp` (SQL Server) e `a # b` (PostgreSQL) não são comentários.
        let hash_comment = c == '#' && line_start && rest[1..].starts_with([' ', '\t']);
        let after_word = !space
            && out
                .last()
                .is_some_and(|(_, t)| t.ends_with(char::is_alphanumeric));
        let quote_end = match c {
            '\'' | '"' | '`' => Some(c),
            // No PostgreSQL, colchetes são arrays, não identificadores.
            '[' if dialect != Dialect::PostgreSql => Some(']'),
            _ => None,
        };
        let len = if c.is_whitespace() {
            space = true;
            line_start |= c == '\n';
            rest = &rest[c.len_utf8()..];
            continue;
        } else if rest.starts_with("--") || hash_comment {
            space = true;
            rest = &rest[rest.find('\n').unwrap_or(rest.len())..];
            continue;
        } else if rest.starts_with("/*") {
            let len = 4 + rest[2..]
                .find("*/")
                .ok_or("Há um comentário /* sem fechamento.")?;
            // Dicas do otimizador (/*+ */) e comentários executáveis (/*! */) mudam a consulta.
            if !rest[2..].starts_with(['+', '!']) {
                space = true;
                rest = &rest[len..];
                continue;
            }
            len
        } else if let Some(end) = quote_end {
            2 + rest[1..]
                .find(end)
                .ok_or_else(|| format!("Há um {c} sem fechamento."))?
        } else if c == '$' && !after_word {
            dollar_quoted(rest).unwrap_or(1)
        } else {
            c.len_utf8()
        };

        out.push((space, &rest[..len]));
        rest = &rest[len..];
        space = false;
        line_start = false;
    }
    Ok(out)
}

/// Tamanho de um texto `$tag$...$tag$` do PostgreSQL no início de `s`.
fn dollar_quoted(s: &str) -> Option<usize> {
    let tag = &s[..s[1..].find('$')? + 2];
    let name = &tag[1..tag.len() - 1];
    if name.starts_with(|c: char| c.is_ascii_digit())
        || !name.chars().all(|c| c.is_alphanumeric() || c == '_')
    {
        return None;
    }
    Some(tag.len() * 2 + s[tag.len()..].find(tag)?)
}

#[cfg(test)]
mod tests {
    use super::{Dialect::*, *};

    #[test]
    fn formats_common_queries() {
        assert_eq!(
            format("select id, nome from clientes where id = 1 and ativo", Generic).unwrap(),
            "select\n  id,\n  nome\nfrom\n  clientes\nwhere\n  id = 1\n  and ativo"
        );
    }

    #[test]
    fn formats_syntax_of_each_dialect() {
        for (dialect, sql) in [
            (
                SqlServer,
                "SELECT [Nome  do Cliente] FROM #tmp WHERE a <> 'x  y' -- fim",
            ),
            (
                PostgreSql,
                "SELECT dados->>'id', x::int FROM t WHERE a = $1 AND n = 'x  -- y'",
            ),
            (
                PostgreSql,
                "SELECT arr[1], tags || ARRAY['a  b'] FROM t /* nota  1 */ LIMIT 10",
            ),
            (Generic, "INSERT INTO t (a) VALUES (:nome), (?), ('it''s  ok')"),
            (Generic, "SELECT `col  una`, \"c  d\" FROM t"),
        ] {
            let out = format(sql, dialect).unwrap_or_else(|e| panic!("{sql}: {e}"));
            assert!(out.lines().count() > 2, "{out}");
        }
    }

    #[test]
    fn refuses_to_change_the_content() {
        assert!(
            format("SELECT [Nome  do Cliente] FROM t", Generic)
                .unwrap_err()
                .contains("dialeto")
        );
    }

    #[test]
    fn minifies_outside_quotes_only() {
        assert_eq!(
            minify(
                "SELECT  a, -- nota\n  'x  -- y', \"c  d\"\n\nFROM t /* fim */ WHERE n = 'it''s  ok'",
                Generic
            )
            .unwrap(),
            "SELECT a, 'x  -- y', \"c  d\" FROM t WHERE n = 'it''s  ok'"
        );
        assert_eq!(minify("SELECT  [a  b]", SqlServer).unwrap(), "SELECT [a  b]");
    }

    #[test]
    fn minify_keeps_hints_dollar_quotes_and_temp_tables() {
        assert_eq!(
            minify("SELECT /*+ FULL(t) */  1", Generic).unwrap(),
            "SELECT /*+ FULL(t) */ 1"
        );
        assert_eq!(
            minify("DO  $fn$ a  -- b\n$fn$ ;", PostgreSql).unwrap(),
            "DO $fn$ a  -- b\n$fn$ ;"
        );
        assert_eq!(minify("SELECT $1,  $2", PostgreSql).unwrap(), "SELECT $1, $2");
        assert_eq!(
            minify("# nota\nSELECT 1 FROM\n  #tmp", Generic).unwrap(),
            "SELECT 1 FROM #tmp"
        );
    }

    #[test]
    fn rejects_unclosed_quotes_and_comments() {
        assert!(minify("SELECT 'a", Generic).is_err());
        assert!(minify("SELECT /* a", Generic).is_err());
    }
}
