//! Telefone e e-mail.
use super::{random_digits, uf::Uf};

/// DDDs em uso, por estado (Plano Geral de Códigos Nacionais da Anatel).
#[rustfmt::skip]
const DDDS: [(&str, &[u8]); 27] = [
    ("AC", &[68]), ("AL", &[82]), ("AM", &[92, 97]), ("AP", &[96]), ("BA", &[71, 73, 74, 75, 77]),
    ("CE", &[85, 88]), ("DF", &[61]), ("ES", &[27, 28]), ("GO", &[62, 64]), ("MA", &[98, 99]),
    ("MG", &[31, 32, 33, 34, 35, 37, 38]), ("MS", &[67]), ("MT", &[65, 66]), ("PA", &[91, 93, 94]),
    ("PB", &[83]), ("PE", &[81, 87]), ("PI", &[86, 89]), ("PR", &[41, 42, 43, 44, 45, 46]),
    ("RJ", &[21, 22, 24]), ("RN", &[84]), ("RO", &[69]), ("RR", &[95]), ("RS", &[51, 53, 54, 55]),
    ("SC", &[47, 48, 49]), ("SE", &[79]), ("SP", &[11, 12, 13, 14, 15, 16, 17, 18, 19]), ("TO", &[63]),
];

pub fn phone(uf: &Uf, landline: bool) -> String {
    let (_, ddds) = DDDS
        .iter()
        .find(|(sigla, _)| *sigla == uf.sigla)
        .expect("todo estado tem DDD");
    phone_in(*fastrand::choice(*ddds).unwrap(), landline)
}

pub fn phone_in(ddd: u8, landline: bool) -> String {
    if landline {
        format!("{ddd}{}{}", fastrand::u8(2..=5), random_digits(7))
    } else {
        format!("{ddd}9{}{}", fastrand::u8(6..=9), random_digits(7))
    }
}

/// Tira o código do país, que só aparece em números com 12 ou 13 dígitos.
pub fn local(raw: &str) -> &str {
    raw.strip_prefix("55").filter(|_| raw.len() >= 12).unwrap_or(raw)
}

pub fn check_phone(raw: &str) -> Result<String, String> {
    if !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Telefones só têm números.".into());
    }
    if ![10, 11].contains(&raw.len()) {
        return Err(format!(
            "Deveria ter 10 ou 11 dígitos com o DDD, mas tem {}.",
            raw.len()
        ));
    }
    let ddd = &raw[..2];
    let (uf, _) = DDDS
        .iter()
        .find(|(_, ddds)| ddds.iter().any(|d| d.to_string() == ddd))
        .ok_or_else(|| format!("O DDD {ddd} não existe."))?;
    match (raw.len(), raw.as_bytes()[2]) {
        (11, b'9') => Ok(format!("Celular válido. DDD de {uf}.")),
        (11, _) => Err("Celulares começam com 9 depois do DDD.".into()),
        (_, b'2'..=b'5') => Ok(format!("Telefone fixo válido. DDD de {uf}.")),
        _ => Err("Telefones fixos começam com 2, 3, 4 ou 5 depois do DDD.".into()),
    }
}
