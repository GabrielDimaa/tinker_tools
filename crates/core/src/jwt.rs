use crate::{base64::decode_bytes, json};
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize)]
pub struct Jwt {
    pub header: String,
    pub payload: String,
    pub alg: Option<String>,
    /// Datas em segundos desde a época Unix, como no token.
    pub iat: Option<f64>,
    pub nbf: Option<f64>,
    pub exp: Option<f64>,
}

/// Só decodifica: a assinatura não é verificada.
pub fn decode(token: &str) -> Result<Jwt, String> {
    let token = token.trim();
    let token = match token.split_once(char::is_whitespace) {
        Some((scheme, rest)) if scheme.eq_ignore_ascii_case("bearer") => rest.trim(),
        _ => token,
    };
    let parts: Vec<&str> = token.split('.').collect();
    let (header, payload) = match parts[..] {
        [header, payload, _signature] => (header, payload),
        [_, _, _, _, _] => {
            return Err("Este token é criptografado (JWE). Sem a chave, não dá para ler o conteúdo.".into());
        }
        _ => return Err("Um JWT tem três partes separadas por ponto.".into()),
    };
    let (header, header_json) = part(header, "header")?;
    let (payload, claims) = part(payload, "payload")?;
    let time = |name: &str| claims.get(name).and_then(Value::as_f64);

    Ok(Jwt {
        alg: header_json.get("alg").and_then(Value::as_str).map(Into::into),
        iat: time("iat"),
        nbf: time("nbf"),
        exp: time("exp"),
        header,
        payload,
    })
}

fn part(encoded: &str, name: &str) -> Result<(String, Value), String> {
    let invalid = || format!("O {name} do token não contém um JSON válido em Base64.");
    let text = String::from_utf8(decode_bytes(encoded).map_err(|_| invalid())?).map_err(|_| invalid())?;
    let value = serde_json::from_str(&text).map_err(|_| invalid())?;
    Ok((json::format(&text)?, value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base64::encode;

    fn token(header: &str, payload: &str) -> String {
        format!("{}.{}.assinatura", encode(header, true), encode(payload, true))
    }

    #[test]
    fn decodes_header_payload_and_dates() {
        let jwt = decode(&token(
            r#"{"alg":"HS256"}"#,
            r#"{"nome":"Zé","exp":1700000000,"iat":1.5}"#,
        ))
        .unwrap();
        assert_eq!(jwt.alg.as_deref(), Some("HS256"));
        assert_eq!(
            (jwt.exp, jwt.iat, jwt.nbf),
            (Some(1_700_000_000.0), Some(1.5), None)
        );
        assert_eq!(
            jwt.payload,
            "{\n  \"nome\": \"Zé\",\n  \"exp\": 1700000000,\n  \"iat\": 1.5\n}"
        );
    }

    #[test]
    fn accepts_bearer_prefix_and_empty_signature() {
        let unsigned = format!(
            "  Bearer {}.{}. ",
            encode(r#"{"alg":"none"}"#, true),
            encode("{}", true)
        );
        assert_eq!(decode(&unsigned).unwrap().alg.as_deref(), Some("none"));
    }

    #[test]
    fn explains_what_is_wrong() {
        assert!(decode("abc").unwrap_err().contains("três partes"));
        assert!(decode("a.b.c.d.e").unwrap_err().contains("JWE"));
        assert!(decode(&token("{}", "nada")).unwrap_err().contains("payload"));
    }
}
