//! Documentos brasileiros: gerar, validar e formatar.
mod card;
mod contact;
mod documents;
mod ie;
mod nfe;
pub mod profile;
mod uf;
mod vehicle;

use serde::{Deserialize, Serialize};
use uf::Uf;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Doc {
    Cpf,
    Cnpj,
    Cnh,
    Renavam,
    Pis,
    Titulo,
    Placa,
    Cep,
    Nfe,
    Cartao,
    Ie,
    Telefone,
}

#[derive(Debug, Serialize)]
pub struct Check {
    pub valid: bool,
    /// O motivo quando inválido; o que o número revela quando válido.
    pub message: String,
    pub raw: String,
    /// Vazio quando o tamanho não permite aplicar a máscara.
    pub masked: String,
}

/// `uf` vazia sorteia o estado. `variant` escolhe o tipo em CNPJ, placa, NF-e e cartão.
pub fn generate(doc: Doc, uf: &str, variant: &str, masked: bool, count: u32) -> Result<Vec<String>, String> {
    crate::check_count(count)?;
    let uf = if uf.is_empty() {
        None
    } else {
        Some(uf::by_sigla(uf)?)
    };
    Ok((0..count)
        .map(|_| {
            let uf = uf.unwrap_or_else(uf::random);
            let raw = generate_one(doc, uf, variant);
            if masked { mask(doc, uf.sigla, &raw) } else { raw }
        })
        .collect())
}

fn generate_one(doc: Doc, uf: &Uf, variant: &str) -> String {
    match doc {
        Doc::Cpf => documents::cpf(),
        Doc::Cnpj => documents::cnpj(variant == "alfanumerico"),
        Doc::Cnh => vehicle::cnh(),
        Doc::Renavam => vehicle::renavam(),
        Doc::Pis => documents::pis(),
        Doc::Titulo => documents::titulo(uf),
        Doc::Placa => vehicle::placa(variant == "antiga"),
        Doc::Cep => uf::cep(uf.ceps[fastrand::usize(..uf.ceps.len())]),
        Doc::Nfe => nfe::generate(uf, variant == "nfce"),
        Doc::Cartao => card::generate(variant),
        Doc::Ie => ie::generate(uf),
        Doc::Telefone => contact::phone(uf, variant == "fixo"),
    }
}

/// `uf` só importa na inscrição estadual; vazia, procura os estados em que o número passa.
pub fn check(doc: Doc, uf: &str, text: &str) -> Check {
    let phone = doc == Doc::Telefone;
    let mut raw: String = text
        .chars()
        .filter(|c| !is_separator(*c) && !(phone && matches!(c, '(' | ')' | '+')))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if phone {
        raw = contact::local(&raw).into();
    }
    let result = match raw.chars().find(|c| !c.is_ascii_alphanumeric()) {
        Some(c) => Err(format!("O caractere \"{c}\" não faz parte deste documento.")),
        None => inspect(doc, uf, &raw),
    };
    Check {
        valid: result.is_ok(),
        message: result.unwrap_or_else(|e| e),
        masked: if raw.is_ascii() {
            mask(doc, uf, &raw)
        } else {
            String::new()
        },
        raw,
    }
}

fn is_separator(c: char) -> bool {
    c.is_whitespace() || matches!(c, '.' | '-' | '/')
}

fn inspect(doc: Doc, uf: &str, raw: &str) -> Result<String, String> {
    match doc {
        Doc::Cpf => documents::check_cpf(raw),
        Doc::Cnpj => documents::check_cnpj(raw),
        Doc::Cnh => vehicle::check_cnh(raw),
        Doc::Renavam => vehicle::check_renavam(raw),
        Doc::Pis => documents::check_pis(raw),
        Doc::Titulo => documents::check_titulo(raw),
        Doc::Placa => vehicle::check_placa(raw),
        Doc::Cep => uf::check_cep(raw),
        Doc::Nfe => nfe::check(raw),
        Doc::Cartao => card::check(raw),
        Doc::Ie => ie::check(uf, raw),
        Doc::Telefone => contact::check_phone(raw),
    }
}

/// Aplica a máscara usual do documento; `raw` deve ser ASCII.
fn mask(doc: Doc, uf: &str, raw: &str) -> String {
    let pattern = match doc {
        Doc::Cpf => "###.###.###-##",
        Doc::Cnpj => "##.###.###/####-##",
        Doc::Cnh => "###########",
        Doc::Renavam => "##########-#",
        Doc::Pis => "###.#####.##-#",
        Doc::Titulo => "#### #### ####",
        Doc::Placa if raw.len() == 7 && raw.as_bytes()[4].is_ascii_alphabetic() => "#######",
        Doc::Placa => "###-####",
        Doc::Cep => "#####-###",
        Doc::Nfe => "#### #### #### #### #### #### #### #### #### #### ####",
        Doc::Cartao if raw.len() == 15 => "#### ###### #####",
        Doc::Cartao => "#### #### #### ####",
        Doc::Telefone if raw.len() == 10 => "(##) ####-####",
        Doc::Telefone => "(##) #####-####",
        Doc::Ie => return ie::mask(uf, raw),
    };
    apply_mask(pattern, raw)
}

fn apply_mask(pattern: &str, raw: &str) -> String {
    if pattern.matches('#').count() != raw.len() {
        return String::new();
    }
    let mut chars = raw.chars();
    pattern
        .chars()
        .filter_map(|p| if p == '#' { chars.next() } else { Some(p) })
        .collect()
}

// Apoio aos cálculos ---------------------------------------------------------

/// Valor usado no módulo 11: ASCII menos 48, então '0'..'9' valem 0..9 e 'A' vale 17.
fn values(raw: &str) -> Vec<u32> {
    raw.bytes().map(|b| u32::from(b) - 48).collect()
}

/// Dígito por módulo 11 com pesos da direita para a esquerda, de 2 até `max_weight`, em ciclo.
fn mod11(raw: &str, max_weight: u32) -> u32 {
    let sum: u32 = values(raw)
        .iter()
        .rev()
        .zip((2..=max_weight).cycle())
        .map(|(v, w)| v * w)
        .sum();
    match sum % 11 {
        0 | 1 => 0,
        r => 11 - r,
    }
}

fn with_digit(mut raw: String, max_weight: u32) -> String {
    let digit = mod11(&raw, max_weight);
    raw.push_str(&digit.to_string());
    raw
}

fn random_digits(len: usize) -> String {
    std::iter::repeat_with(|| fastrand::digit(10)).take(len).collect()
}

fn expect_digits(raw: &str, len: usize) -> Result<(), String> {
    if !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Este documento só tem números.".into());
    }
    expect_len(raw, len)
}

fn expect_len(raw: &str, len: usize) -> Result<(), String> {
    match raw.len() {
        n if n == len => Ok(()),
        n => Err(format!("Deveria ter {len} caracteres, mas tem {n}.")),
    }
}

fn same_digits(raw: &str) -> bool {
    raw.bytes().all(|b| Some(b) == raw.bytes().next())
}

fn wrong_digit(expected: impl std::fmt::Display) -> String {
    format!("Dígito verificador incorreto. O esperado é {expected}.")
}

#[cfg(test)]
mod tests {
    use super::{Doc::*, *};

    const ALL: [Doc; 11] = [
        Cpf, Cnpj, Cnh, Renavam, Pis, Titulo, Placa, Cep, Nfe, Cartao, Telefone,
    ];
    const VARIANTS: [&str; 8] = [
        "",
        "fixo",
        "alfanumerico",
        "antiga",
        "nfce",
        "amex",
        "elo",
        "mastercard",
    ];

    #[test]
    fn everything_generated_is_valid_and_round_trips_the_mask() {
        for doc in ALL {
            for variant in VARIANTS {
                for raw in generate(doc, "", variant, false, 300).unwrap() {
                    let from_raw = check(doc, "", &raw);
                    assert!(from_raw.valid, "{doc:?} {variant} {raw}: {}", from_raw.message);
                    assert!(!from_raw.masked.is_empty(), "{doc:?} {raw}");
                    let from_masked = check(doc, "", &from_raw.masked.to_lowercase());
                    assert!(from_masked.valid);
                    assert_eq!(from_masked.raw, raw);
                }
            }
        }
    }

    #[test]
    fn changing_the_last_digit_invalidates() {
        for doc in [Cpf, Cnpj, Cnh, Renavam, Pis, Titulo, Nfe, Cartao] {
            for mut raw in generate(doc, "PR", "", false, 200).unwrap() {
                let last = raw.pop().unwrap().to_digit(10).unwrap();
                raw.push_str(&((last + 1) % 10).to_string());
                assert!(!check(doc, "", &raw).valid, "{doc:?} {raw}");
            }
        }
    }

    #[test]
    fn respects_the_chosen_state() {
        for uf in uf::ALL {
            for doc in [Titulo, Cep, Nfe, Telefone] {
                let raw = generate(doc, uf.sigla, "", false, 1).unwrap().remove(0);
                let message = check(doc, "", &raw).message;
                assert!(message.contains(uf.sigla), "{doc:?} {}: {message}", uf.sigla);
            }
        }
        assert!(generate(Cep, "XX", "", false, 1).is_err());
    }

    #[test]
    fn checks_phones_in_the_usual_formats() {
        for text in [
            "+55 (48) 99123-4567",
            "48991234567",
            "5548991234567",
            "(55) 3221-4567",
        ] {
            assert!(check(Telefone, "", text).valid, "{text}");
        }
        assert_eq!(
            check(Telefone, "", "+55 (48) 99123-4567").masked,
            "(48) 99123-4567"
        );
        assert_eq!(
            check(Telefone, "", "(55) 99123-4567").raw,
            "55991234567",
            "55 também é DDD"
        );
        for text in [
            "(20) 99123-4567",
            "(48) 89123-4567",
            "(48) 9123-4567",
            "99123-4567",
        ] {
            assert!(!check(Telefone, "", text).valid, "{text}");
        }
    }

    #[test]
    fn rejects_garbage_without_panicking() {
        for doc in ALL {
            for text in [
                "",
                " ",
                "0",
                "ç",
                "abc",
                "😀😀",
                "１２３",
                "12345678901234567890123456789012345678901234567890",
            ] {
                assert!(!check(doc, "", text).valid, "{doc:?} {text}");
            }
        }
        assert!(generate(Cpf, "", "", true, 0).is_err());
    }
}
