//! QR Code em SVG. A correção de erros fica sempre na média, que recupera cerca de 15% do código.
use qrcode::{Color, EcLevel, QrCode, types::QrError};
use serde::{Deserialize, Serialize};
use std::fmt::Write;

/// Margem clara que os leitores precisam em volta, em módulos.
const QUIET: usize = 4;

#[derive(Debug, Serialize)]
pub struct Qr {
    pub svg: String,
    /// Módulos por lado, já com a margem.
    pub size: usize,
}

pub fn encode(text: &str) -> Result<Qr, String> {
    let code = QrCode::with_error_correction_level(text, EcLevel::M).map_err(|e| match e {
        QrError::DataTooLong => "O texto é longo demais para um QR Code.".to_string(),
        e => format!("Não foi possível gerar o QR Code: {e}."),
    })?;
    let width = code.width();
    let size = width + 2 * QUIET;
    let mut path = String::new();
    for (i, _) in code
        .to_colors()
        .iter()
        .enumerate()
        .filter(|(_, c)| **c == Color::Dark)
    {
        write!(path, "M{} {}h1v1h-1z", i % width + QUIET, i / width + QUIET).unwrap();
    }
    // Preto no branco nos dois temas: leitores falham com as cores invertidas.
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" shape-rendering="crispEdges"><rect width="{size}" height="{size}" fill="#fff"/><path d="{path}" fill="#000"/></svg>"##
    );
    Ok(Qr { svg, size })
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Security {
    Wpa,
    Wep,
    Open,
}

/// Texto que as câmeras do Android e do iPhone reconhecem como uma rede Wi-Fi.
pub fn wifi(ssid: &str, password: &str, security: Security) -> Result<String, String> {
    if ssid.is_empty() {
        return Err("Digite o nome da rede.".into());
    }
    let escape = |s: &str| {
        s.chars().fold(String::new(), |mut out, c| {
            if matches!(c, '\\' | ';' | ',' | ':' | '"') {
                out.push('\\');
            }
            out.push(c);
            out
        })
    };
    let ssid = escape(ssid);
    Ok(match security {
        Security::Open => format!("WIFI:T:nopass;S:{ssid};;"),
        Security::Wpa => format!("WIFI:T:WPA;S:{ssid};P:{};;", escape(password)),
        Security::Wep => format!("WIFI:T:WEP;S:{ssid};P:{};;", escape(password)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_the_code_with_a_margin() {
        let qr = encode("https://github.com/GabrielDimaa/tinker_tools").unwrap();
        // 44 bytes cabem na versão 4 (33 módulos), mais a margem de 4 de cada lado.
        assert_eq!(qr.size, 41);
        assert!(
            qr.svg
                .starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 41 41""#)
        );
        // O canto do padrão de localização é escuro e fica logo depois da margem.
        assert!(qr.svg.contains(r#"<path d="M4 4h1v1h-1z"#));
        assert!(!qr.svg.contains("M0 0h1"));
    }

    #[test]
    fn refuses_what_does_not_fit() {
        assert!(encode(&"a".repeat(5000)).unwrap_err().contains("longo demais"));
    }

    #[test]
    fn writes_wifi_networks() {
        assert_eq!(
            wifi("Escritório", "s3nha", Security::Wpa).unwrap(),
            "WIFI:T:WPA;S:Escritório;P:s3nha;;"
        );
        assert_eq!(
            wifi(r#"a;b,c:d"e\f"#, "x;y", Security::Wep).unwrap(),
            r#"WIFI:T:WEP;S:a\;b\,c\:d\"e\\f;P:x\;y;;"#
        );
        assert_eq!(
            wifi("Visitantes", "ignorada", Security::Open).unwrap(),
            "WIFI:T:nopass;S:Visitantes;;"
        );
        assert!(wifi("", "x", Security::Wpa).is_err());
    }
}
