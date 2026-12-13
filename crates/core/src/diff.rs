//! Diff semântico de JSON e XML: ignora a ordem dos campos, espaços e a forma de escrever valores.
use crate::json;
use serde::Serialize;
use serde_json::value::RawValue;
use std::collections::{BTreeMap, HashMap};

/// Limite de aninhamento, para não estourar a pilha.
const MAX_DEPTH: usize = 128;
/// shortcut: a tela recebe só as primeiras diferenças; paginar se alguém precisar de mais.
const MAX_SHOWN: usize = 500;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Changed,
    Removed,
    Added,
}

#[derive(Debug, Serialize)]
pub struct Difference {
    pub kind: Kind,
    pub path: String,
    pub left: Option<String>,
    pub right: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub format: &'static str,
    pub total: usize,
    pub differences: Vec<Difference>,
}

struct Node {
    /// Trecho como veio no documento, para exibir.
    text: String,
    value: Value,
}

#[derive(PartialEq)]
enum Value {
    /// Forma canônica do valor: "1.0" e "1" são iguais, mas o texto "1" e o número 1 não.
    Scalar(String),
    Group(Group, Fields),
}

#[derive(Clone, Copy, PartialEq)]
enum Group {
    Object,
    Array,
    Element,
}

/// O índice distingue itens de lista e elementos XML repetidos.
type Fields = BTreeMap<(String, usize), Node>;

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

pub fn compare(left: &str, right: &str) -> Result<Report, String> {
    let clean = |s| str::trim_start_matches(s, '\u{feff}').trim();
    let (left, right) = (clean(left), clean(right));
    let is_xml = left.starts_with('<');
    if is_xml != right.starts_with('<') {
        return Err("Um lado é JSON e o outro é XML. Compare dois do mesmo formato.".into());
    }
    let parse = if is_xml { parse_xml } else { parse_json };
    let left = parse(left).map_err(|e| format!("Original: {e}"))?;
    let right = parse(right).map_err(|e| format!("Novo: {e}"))?;

    let mut differences = Vec::new();
    walk("", &left, &right, &mut differences);
    let total = differences.len();
    differences.truncate(MAX_SHOWN);
    Ok(Report {
        format: if is_xml { "XML" } else { "JSON" },
        total,
        differences,
    })
}

fn walk(path: &str, left: &Node, right: &Node, out: &mut Vec<Difference>) {
    let mut push = |kind, path: String, left: Option<&Node>, right: Option<&Node>| {
        let text = |n: Option<&Node>| n.map(|n| n.text.clone());
        out.push(Difference {
            kind,
            path,
            left: text(left),
            right: text(right),
        });
    };
    match (&left.value, &right.value) {
        (Value::Group(lk, l), Value::Group(rk, r)) if lk == rk => {
            for (key, node) in l {
                let path = join(path, *lk, key);
                match r.get(key) {
                    Some(other) => walk(&path, node, other, out),
                    None => out.push(Difference {
                        kind: Kind::Removed,
                        path,
                        left: Some(node.text.clone()),
                        right: None,
                    }),
                }
            }
            for (key, node) in r.iter().filter(|(key, _)| !l.contains_key(*key)) {
                out.push(Difference {
                    kind: Kind::Added,
                    path: join(path, *lk, key),
                    left: None,
                    right: Some(node.text.clone()),
                });
            }
        }
        (l, r) if l == r => {}
        _ => push(
            Kind::Changed,
            if path.is_empty() {
                "(raiz)".into()
            } else {
                path.into()
            },
            Some(left),
            Some(right),
        ),
    }
}

fn join(path: &str, group: Group, (name, index): &(String, usize)) -> String {
    match group {
        Group::Array => format!("{path}[{index}]"),
        Group::Object => {
            let simple = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || "_-$".contains(c));
            match (simple, path.is_empty()) {
                (true, true) => name.clone(),
                (true, false) => format!("{path}.{name}"),
                (false, _) => format!("{path}[{name:?}]"),
            }
        }
        Group::Element => {
            let slash = if path.is_empty() { "" } else { "/" };
            let position = if *index == 0 {
                String::new()
            } else {
                format!("[{}]", index + 1)
            };
            format!("{path}{slash}{name}{position}")
        }
    }
}

// JSON -----------------------------------------------------------------------

fn parse_json(input: &str) -> Result<Node, String> {
    let compact = json::minify(input)?;
    json_node(&compact, 0)
}

/// Lê um nível por vez, guardando o texto original: assim números grandes não são arredondados.
fn json_node(raw: &str, depth: usize) -> Result<Node, String> {
    too_deep(depth)?;
    let fail = |_| "Não foi possível ler o JSON.".to_string();
    let value = match raw.as_bytes().first() {
        Some(b'{') => {
            let fields: HashMap<String, &RawValue> = serde_json::from_str(raw).map_err(fail)?;
            let fields = fields
                .into_iter()
                .map(|(name, v)| Ok(((name, 0), json_node(v.get(), depth + 1)?)));
            Value::Group(Group::Object, fields.collect::<Result<_, String>>()?)
        }
        Some(b'[') => {
            let items: Vec<&RawValue> = serde_json::from_str(raw).map_err(fail)?;
            let items = items
                .into_iter()
                .enumerate()
                .map(|(i, v)| Ok(((String::new(), i), json_node(v.get(), depth + 1)?)));
            Value::Group(Group::Array, items.collect::<Result<_, String>>()?)
        }
        Some(b'"') => Value::Scalar(match serde_json::from_str::<String>(raw) {
            Ok(text) => format!("\"{text}"),
            Err(_) => raw.into(), // escape que não forma texto válido, como \ud800 sozinho
        }),
        Some(b'-' | b'0'..=b'9') => Value::Scalar(canonical_number(raw)),
        _ => Value::Scalar(raw.into()),
    };
    Ok(Node {
        text: raw.into(),
        value,
    })
}

/// Reduz um número JSON a "sinal dígitos e expoente": 1, 1.0 e 10e-1 viram a mesma forma.
fn canonical_number(raw: &str) -> String {
    let (sign, unsigned) = raw.strip_prefix('-').map_or(("", raw), |rest| ("-", rest));
    let (mantissa, exponent) = unsigned.split_once(['e', 'E']).unwrap_or((unsigned, "0"));
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{integer}{fraction}");
    let digits = digits.trim_start_matches('0');
    let significant = digits.trim_end_matches('0');
    if significant.is_empty() {
        return "0".into();
    }
    let Ok(exponent) = exponent.parse::<i64>() else {
        return raw.into();
    };
    let exponent = i128::from(exponent) - fraction.len() as i128 + (digits.len() - significant.len()) as i128;
    format!("{sign}{significant}e{exponent}")
}

// XML ------------------------------------------------------------------------

fn parse_xml(input: &str) -> Result<Node, String> {
    let document = roxmltree::Document::parse(input).map_err(|e| {
        let pos = e.pos();
        match e {
            roxmltree::Error::DtdDetected => "XML com DTD não é aceito, por segurança.".to_string(),
            _ => format!("XML inválido na linha {}, coluna {}.", pos.row, pos.col),
        }
    })?;
    let root = document.root_element();
    let node = xml_node(root, None, 0)?;
    let text = node.text.clone();
    let fields = BTreeMap::from([((root.tag_name().name().to_string(), 0), node)]);
    Ok(Node {
        text,
        value: Value::Group(Group::Element, fields),
    })
}

fn xml_node(element: roxmltree::Node, parent_ns: Option<&str>, depth: usize) -> Result<Node, String> {
    too_deep(depth)?;
    let scalar = |text: &str| Node {
        text: text.into(),
        value: Value::Scalar(text.into()),
    };
    let namespace = element.tag_name().namespace();
    let mut fields = Fields::new();
    let mut counts: HashMap<&str, usize> = HashMap::new();

    // O prefixo não importa, só o endereço do namespace quando ele muda.
    if namespace != parent_ns {
        fields.insert(("@xmlns".into(), 0), scalar(namespace.unwrap_or_default()));
    }
    for attribute in element.attributes() {
        let name = match attribute.namespace() {
            Some(ns) => format!("@{{{ns}}}{}", attribute.name()),
            None => format!("@{}", attribute.name()),
        };
        fields.insert((name, 0), scalar(attribute.value()));
    }
    for child in element.children().filter(|c| c.is_element()) {
        let name = child.tag_name().name();
        let index = counts.entry(name).or_default();
        fields.insert((name.into(), *index), xml_node(child, namespace, depth + 1)?);
        *index += 1;
    }
    let text: String = element
        .children()
        .filter(|c| c.is_text())
        .filter_map(|c| c.text())
        .collect();
    let text = text.trim();
    if fields.is_empty() {
        return Ok(scalar(text));
    }
    if !text.is_empty() {
        fields.insert(("texto()".into(), 0), scalar(text));
    }
    let source = element.document().input_text()[element.range()].to_string();
    Ok(Node {
        text: source,
        value: Value::Group(Group::Element, fields),
    })
}

fn too_deep(depth: usize) -> Result<(), String> {
    if depth > MAX_DEPTH {
        Err(format!("O documento passa de {MAX_DEPTH} níveis de aninhamento."))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(left: &str, right: &str) -> Vec<String> {
        compare(left, right)
            .unwrap()
            .differences
            .into_iter()
            .map(|d| {
                let side = |s: Option<String>| s.unwrap_or("-".into());
                format!("{:?} {} {} {}", d.kind, d.path, side(d.left), side(d.right))
            })
            .collect()
    }

    #[test]
    fn json_ignores_field_order_spacing_and_notation() {
        let left = r#"{"a": 1.0, "b": {"x": "ç", "y": [1, 2]}, "c": 1e2}"#;
        let right = r#"{"c":100,"b":{"y":[1,2],"x":"ç"},"a":1}"#;
        assert!(summary(left, right).is_empty());
    }

    #[test]
    fn json_reports_each_kind_with_its_path() {
        assert_eq!(
            summary(
                r#"{"id":1,"old":true,"items":[{"q":1},{"q":2}],"a.b":1}"#,
                r#"{"id":"1","items":[{"q":1},{"q":3},{}],"a.b":2}"#
            ),
            [
                r#"Changed ["a.b"] 1 2"#,
                r#"Changed id 1 "1""#,
                "Changed items[1].q 2 3",
                "Added items[2] - {}",
                "Removed old true -",
            ]
        );
    }

    #[test]
    fn json_distinguishes_big_numbers_types_and_null() {
        assert_eq!(
            summary("12345678901234567890123", "12345678901234567890124").len(),
            1
        );
        assert_eq!(summary("[]", "{}"), ["Changed (raiz) [] {}"]);
        assert_eq!(summary(r#"{"a":null}"#, "{}"), ["Removed a null -"]);
        assert_eq!(summary(r#"["true","-"]"#, r#"[true,"-"]"#).len(), 1);
    }

    #[test]
    fn numbers_have_one_canonical_form() {
        for same in ["100", "100.0", "1e2", "1.00E+2", "1000e-1"] {
            assert_eq!(canonical_number(same), canonical_number("100"), "{same}");
        }
        assert_eq!(canonical_number("-0.0"), canonical_number("0"));
        assert_ne!(canonical_number("-1"), canonical_number("1"));
        assert_ne!(canonical_number("10"), canonical_number("1"));
    }

    #[test]
    fn xml_ignores_order_prefixes_comments_and_spacing() {
        let left = r#"<?xml version="1.0"?><n:nota xmlns:n="urn:x" b="2" a="1"><n:x>1</n:x><!-- c --><n:y/></n:nota>"#;
        let right = "<nota xmlns=\"urn:x\" a=\"1\" b=\"2\">\n  <y></y>\n  <x> <![CDATA[1]]> </x>\n</nota>";
        assert!(summary(left, right).is_empty());
    }

    #[test]
    fn xml_reports_attributes_repeated_elements_and_namespace() {
        assert_eq!(
            summary(
                r#"<a id="1"><i>1</i><i>2</i></a>"#,
                r#"<a id="2"><i>1</i><i>3</i><i>4</i></a>"#
            ),
            ["Changed a/@id 1 2", "Changed a/i[2] 2 3", "Added a/i[3] - 4"]
        );
        assert_eq!(
            summary(r#"<a xmlns="u1"/>"#, r#"<a xmlns="u2"/>"#),
            ["Changed a/@xmlns u1 u2"]
        );
        assert_eq!(summary("<a/>", "<b/>"), ["Removed a  -", "Added b - "]);
    }

    #[test]
    fn explains_invalid_input() {
        let error = |l, r| compare(l, r).unwrap_err();
        assert!(error("{}", "<a/>").contains("outro é XML"));
        assert!(error("{", "{}").starts_with("Original: JSON incompleto"));
        assert!(error("<a/>", "<a>").starts_with("Novo: XML inválido"));
        assert!(error("<!DOCTYPE a [<!ENTITY x \"y\">]><a/>", "<a/>").contains("DTD"));
        let deep = "[".repeat(100_000) + &"]".repeat(100_000);
        assert!(compare(&deep, &deep).is_err());
    }

    #[test]
    fn caps_what_is_shown_but_counts_everything() {
        let many = format!("[{}]", vec!["1"; 2000].join(","));
        let report = compare(&many, "[]").unwrap();
        assert_eq!((report.total, report.differences.len()), (2000, MAX_SHOWN));
    }
}
