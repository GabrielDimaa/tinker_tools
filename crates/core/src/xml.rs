//! Formata e minifica XML reaproveitando o texto original: atributos, escapes e CDATA ficam como vieram.
// Minificar só tira a indentação (espaço com quebra de linha entre as tags). Formatar tira todo espaço entre as
// tags e em volta de cada texto.
// shortcut: os dois ignoram xml:space="preserve"; respeitar se alguém precisar.

/// Confere o XML e devolve o documento, com a mensagem de erro pronta para a tela.
pub(crate) fn parse(input: &str) -> Result<roxmltree::Document<'_>, String> {
    roxmltree::Document::parse(input).map_err(|e| {
        let pos = e.pos();
        match e {
            roxmltree::Error::DtdDetected => "XML com DTD não é aceito, por segurança.".to_string(),
            _ => format!("XML inválido na linha {}, coluna {}.", pos.row, pos.col),
        }
    })
}

pub fn format(input: &str) -> Result<String, String> {
    rewrite(input, true)
}

pub fn minify(input: &str) -> Result<String, String> {
    rewrite(input, false)
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Open,
    Close,
    /// Elemento vazio, comentário ou instrução de processamento.
    Single,
    /// Texto e CDATA.
    Text,
}

fn rewrite(input: &str, pretty: bool) -> Result<String, String> {
    let input = input.trim_start_matches('\u{feff}');
    parse(input)?;
    let tokens: Vec<_> = tokens(input)
        .into_iter()
        .filter_map(|(kind, text)| match kind {
            Kind::Text if text.trim().is_empty() && (pretty || text.contains('\n')) => None,
            Kind::Text => Some((kind, if pretty { text.trim() } else { text }.to_string())),
            Kind::Single if text.starts_with("<!--") || text.starts_with("<?") => {
                Some((kind, text.to_string()))
            }
            _ => Some((kind, tag(text))),
        })
        .collect();

    let mut lines = Vec::new();
    let mut depth = 0;
    let mut i = 0;
    while i < tokens.len() {
        let (kind, text) = &tokens[i];
        let next = |n: usize| tokens.get(i + n).map(|(k, _)| *k);
        let (line, used) = match kind {
            // Um elemento só com texto fica em uma linha.
            Kind::Open if next(1) == Some(Kind::Text) && next(2) == Some(Kind::Close) => {
                (format!("{text}{}{}", tokens[i + 1].1, tokens[i + 2].1), 3)
            }
            Kind::Open if next(1) == Some(Kind::Close) => (format!("{text}{}", tokens[i + 1].1), 2),
            _ => (text.clone(), 1),
        };
        if *kind == Kind::Close {
            depth -= 1;
        }
        lines.push(if pretty {
            format!("{}{line}", "  ".repeat(depth))
        } else {
            line
        });
        if *kind == Kind::Open && used == 1 {
            depth += 1;
        }
        i += used;
    }
    Ok(lines.join(if pretty { "\n" } else { "" }))
}

/// Divide o texto, já validado, em marcações e textos. Textos e CDATA vizinhos viram um só.
fn tokens(input: &str) -> Vec<(Kind, &str)> {
    let mut out: Vec<(Kind, &str)> = Vec::new();
    let mut start = 0;
    while start < input.len() {
        let rest = &input[start..];
        let len = if let Some(close) = [("<!--", "-->"), ("<![CDATA[", "]]>"), ("<?", "?>")]
            .iter()
            .find_map(|(open, close)| rest.starts_with(open).then_some(close))
        {
            rest.find(close).map_or(rest.len(), |i| i + close.len())
        } else if rest.starts_with('<') {
            let mut quote = None;
            rest.char_indices()
                .find(|&(_, c)| match quote {
                    Some(q) if c == q => {
                        quote = None;
                        false
                    }
                    Some(_) => false,
                    None if c == '"' || c == '\'' => {
                        quote = Some(c);
                        false
                    }
                    None => c == '>',
                })
                .map_or(rest.len(), |(i, _)| i + 1)
        } else {
            rest.find('<').unwrap_or(rest.len())
        };
        let text = &rest[..len];
        let kind = if !text.starts_with('<') || text.starts_with("<![CDATA[") {
            Kind::Text
        } else if text.starts_with("</") {
            Kind::Close
        } else if text.starts_with("<!--") || text.starts_with("<?") || text.ends_with("/>") {
            Kind::Single
        } else {
            Kind::Open
        };
        match out.last_mut() {
            Some((Kind::Text, previous)) if kind == Kind::Text => {
                let from = previous.as_ptr() as usize - input.as_ptr() as usize;
                *previous = &input[from..start + len];
            }
            _ => out.push((kind, text)),
        }
        start += len;
    }
    out
}

/// Junta os espaços e quebras de linha de uma tag, fora dos valores dos atributos.
fn tag(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut quote = None;
    for c in text.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c.is_whitespace() => {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
                continue;
            }
            _ => {}
        }
        out.push(c);
    }
    match out.strip_suffix(" >") {
        Some(start) => format!("{start}>"),
        None => out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "\u{feff}<?xml version=\"1.0\"?>\n<pedido   id=\"7\" obs='a > b'>\
        <cliente>  Ana &amp; Bia </cliente><!-- nota --><itens>\n <item qtd=\"2\"\n >Café</item>\
        <vazio/><vazio></vazio><x><![CDATA[<b>]]> e mais</x></itens></pedido>";

    #[test]
    fn formats_one_element_per_line() {
        assert_eq!(
            format(SOURCE).unwrap(),
            "<?xml version=\"1.0\"?>\n<pedido id=\"7\" obs='a > b'>\n  <cliente>Ana &amp; Bia</cliente>\n  \
             <!-- nota -->\n  <itens>\n    <item qtd=\"2\">Café</item>\n    <vazio/>\n    <vazio></vazio>\n    \
             <x><![CDATA[<b>]]> e mais</x>\n  </itens>\n</pedido>"
        );
    }

    #[test]
    fn minify_and_format_round_trip() {
        let minified = minify(SOURCE).unwrap();
        assert_eq!(
            minified,
            "<?xml version=\"1.0\"?><pedido id=\"7\" obs='a > b'><cliente>  Ana &amp; Bia </cliente><!-- nota -->\
             <itens><item qtd=\"2\">Café</item><vazio/><vazio></vazio><x><![CDATA[<b>]]> e mais</x></itens></pedido>"
        );
        assert_eq!(format(&minified).unwrap(), format(SOURCE).unwrap());
        // Minificar não junta palavras nem muda o valor de um texto.
        assert_eq!(
            minify("<p>Olá <b>mundo</b> !</p>").unwrap(),
            "<p>Olá <b>mundo</b> !</p>"
        );
        assert_eq!(
            minify("<p><b>Olá</b> <i>mundo</i></p>").unwrap(),
            "<p><b>Olá</b> <i>mundo</i></p>"
        );
    }

    #[test]
    fn keeps_mixed_content_in_order() {
        assert_eq!(
            format("<p>Olá <b>mundo</b>!</p>").unwrap(),
            "<p>\n  Olá\n  <b>mundo</b>\n  !\n</p>"
        );
    }

    #[test]
    fn reports_where_the_error_is() {
        assert_eq!(
            format("<a>\n  <b></a>").unwrap_err(),
            "XML inválido na linha 2, coluna 6."
        );
        assert!(format("<!DOCTYPE a><a/>").unwrap_err().contains("DTD"));
        assert!(format("").is_err());
    }
}
