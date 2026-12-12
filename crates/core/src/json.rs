use serde::de::IgnoredAny;
use serde_json::error::Category;

/// Reindenta o texto original em vez de reserializar: preserva a ordem,
/// as chaves repetidas, os escapes e os números exatamente como vieram.
pub fn format(input: &str) -> Result<String, String> {
    rewrite(input, true)
}

pub fn minify(input: &str) -> Result<String, String> {
    rewrite(input, false)
}

fn rewrite(input: &str, pretty: bool) -> Result<String, String> {
    let input = input.trim_start_matches('\u{feff}');
    serde_json::from_str::<IgnoredAny>(input).map_err(|e| describe(&e))?;

    let mut out = String::with_capacity(input.len());
    let mut depth = 0;
    let mut in_string = false;
    let mut escaped = false;
    let newline = |out: &mut String, depth: usize| {
        if pretty {
            out.push('\n');
            out.extend(std::iter::repeat_n("  ", depth));
        }
    };

    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            c if c.is_ascii_whitespace() => {}
            '{' | '[' => {
                out.push(c);
                while chars.next_if(|c| c.is_ascii_whitespace()).is_some() {}
                if let Some(close) = chars.next_if(|c| matches!(c, '}' | ']')) {
                    out.push(close);
                } else {
                    depth += 1;
                    newline(&mut out, depth);
                }
            }
            '}' | ']' => {
                depth -= 1;
                newline(&mut out, depth);
                out.push(c);
            }
            ',' => {
                out.push(c);
                newline(&mut out, depth);
            }
            ':' if pretty => out.push_str(": "),
            _ => {
                in_string = c == '"';
                out.push(c);
            }
        }
    }
    Ok(out)
}

fn describe(error: &serde_json::Error) -> String {
    match error.classify() {
        Category::Eof => "JSON incompleto: o texto termina antes do fechamento.".into(),
        _ => format!(
            "JSON inválido na linha {}, coluna {}.",
            error.line(),
            error.column()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_nested_and_empty_containers() {
        assert_eq!(
            format(r#"{"a":[1,{"b":null}],"c":{ },"d":[ ]}"#).unwrap(),
            "{\n  \"a\": [\n    1,\n    {\n      \"b\": null\n    }\n  ],\n  \"c\": {},\n  \"d\": []\n}"
        );
    }

    #[test]
    fn preserves_big_numbers_order_duplicates_and_escapes() {
        let source = r#"{"z":12345678901234567890123,"a":1.10,"a":"ç \" {,:} \\"}"#;
        assert_eq!(minify(&format(source).unwrap()).unwrap(), source);
    }

    #[test]
    fn accepts_scalars_and_bom() {
        assert_eq!(format("\u{feff} \"a b\" ").unwrap(), "\"a b\"");
    }

    #[test]
    fn reports_where_the_error_is() {
        assert_eq!(
            format("{\n  \"a\": x\n}").unwrap_err(),
            "JSON inválido na linha 2, coluna 8."
        );
        assert!(format("{\"a\":").unwrap_err().contains("incompleto"));
        assert!(format("{} {}").is_err());
        assert!(format("").is_err());
    }
}
