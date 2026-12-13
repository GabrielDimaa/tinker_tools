//! Chave de acesso de NF-e e NFC-e, com CNPJ numérico ou alfanumérico.
use super::{
    Doc, documents, expect_len, mask, mod11,
    uf::{self, Uf},
    with_digit, wrong_digit,
};
use crate::date;

pub fn generate(uf: &Uf, nfce: bool) -> String {
    let (year, month, _) = date::today();
    let model = if nfce { 65 } else { 55 };
    let number = fastrand::u32(1..1_000_000);
    // O código numérico não pode repetir o número da nota.
    let code = std::iter::repeat_with(|| fastrand::u32(1..100_000_000))
        .find(|c| *c != number)
        .unwrap();
    let base = format!(
        "{:02}{:02}{month:02}{}{model}001{number:09}1{code:08}",
        uf.ibge,
        year % 100,
        documents::cnpj(false)
    );
    with_digit(base, 9)
}

/// Regra: Manual de Orientação do Contribuinte e, para letras, Nota Técnica Conjunta 2025.001.
pub fn check(raw: &str) -> Result<String, String> {
    expect_len(raw, 44)?;
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !digits(&raw[..6]) || !digits(&raw[18..]) {
        return Err("Só o CNPJ, da 7ª à 18ª posição, pode ter letras.".into());
    }
    let uf = uf::ALL
        .iter()
        .find(|u| u.ibge.to_string() == raw[..2])
        .ok_or_else(|| format!("O código de estado {} não existe.", &raw[..2]))?;
    let (year, month) = (&raw[2..4], &raw[4..6]);
    if !("01"..="12").contains(&month) {
        return Err(format!("O mês {month} não existe."));
    }
    let model = match &raw[20..22] {
        "55" => "NF-e",
        "65" => "NFC-e",
        other => return Err(format!("O modelo {other} não é de NF-e (55) nem de NFC-e (65).")),
    };
    let digit = mod11(&raw[..43], 9).to_string();
    if raw[43..] != digit {
        return Err(wrong_digit(digit));
    }
    let issuer = &raw[6..20];
    let issuer = if documents::check_cnpj(issuer).is_ok() {
        format!("CNPJ {}", mask(Doc::Cnpj, "", issuer))
    } else if issuer.starts_with("000") && documents::check_cpf(&issuer[3..]).is_ok() {
        format!("CPF {}", mask(Doc::Cpf, "", &issuer[3..]))
    } else {
        return Err("O CNPJ ou CPF do emitente, dentro da chave, é inválido.".into());
    };
    let number = |s: &str| s.trim_start_matches('0').to_string();
    Ok(format!(
        "{model} {}, série {}, {}, {month}/20{year}, emitente {issuer}.",
        number(&raw[25..34]),
        Some(number(&raw[22..25]))
            .filter(|s| !s.is_empty())
            .unwrap_or("0".into()),
        uf.sigla,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_known_key() {
        // Exemplo usual de cálculo do dígito da chave, com DV 5.
        let key = "52060433009911002506550120000007800267301615";
        let info = check(key).unwrap();
        assert_eq!(
            info,
            "NF-e 780, série 12, GO, 04/2006, emitente CNPJ 33.009.911/0025-06."
        );
    }

    #[test]
    fn accepts_alphanumeric_cnpj_and_cpf_issuer() {
        let key = |issuer: &str| with_digit(format!("352612{issuer}55001000000123112345678"), 9);
        assert!(
            check(&key("12ABC34501DE35"))
                .unwrap()
                .contains("12.ABC.345/01DE-35")
        );
        assert!(
            check(&key("00012345678909"))
                .unwrap()
                .contains("CPF 123.456.789-09")
        );
        assert!(check(&key("12ABC34501DE36")).unwrap_err().contains("emitente"));
    }

    #[test]
    fn rejects_wrong_parts() {
        let with = |uf: &str, month: &str, model: &str| {
            check(&with_digit(
                format!("{uf}26{month}12ABC34501DE35{model}001000000123112345678"),
                9,
            ))
        };
        assert!(with("35", "12", "55").is_ok());
        assert!(with("99", "12", "55").is_err());
        assert!(with("35", "13", "55").is_err());
        assert!(with("35", "12", "57").is_err());
    }
}
