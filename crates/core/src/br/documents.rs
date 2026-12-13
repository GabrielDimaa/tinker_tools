//! CPF, CNPJ, PIS/PASEP e título de eleitor.
use super::{
    expect_digits, expect_len, random_digits, same_digits,
    uf::{self, Uf},
    values, with_digit, wrong_digit,
};

pub fn cpf() -> String {
    loop {
        let cpf = with_digit(with_digit(random_digits(9), 10), 11);
        if !same_digits(&cpf) {
            return cpf;
        }
    }
}

pub fn check_cpf(raw: &str) -> Result<String, String> {
    expect_digits(raw, 11)?;
    if same_digits(raw) {
        return Err("Sequências de um só dígito não são CPFs válidos.".into());
    }
    let expected = with_digit(with_digit(raw[..9].into(), 10), 11);
    ensure_suffix(raw, &expected, 2)?;
    Ok("CPF válido.".into())
}

pub fn cnpj(alphanumeric: bool) -> String {
    let mut base = if alphanumeric {
        // A Receita orienta aceitar as 26 letras, tanto na raiz quanto na ordem.
        let mut base: String = std::iter::repeat_with(|| {
            char::from(*fastrand::choice(b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ").unwrap())
        })
        .take(8)
        .collect();
        if base.bytes().all(|b| b.is_ascii_digit()) {
            base.replace_range(..1, "A");
        }
        base
    } else {
        random_digits(8)
    };
    base.push_str("0001");
    with_digit(with_digit(base, 9), 9)
}

/// Regra e exemplos: "Perguntas e Respostas: CNPJ Alfanumérico", Receita Federal.
pub fn check_cnpj(raw: &str) -> Result<String, String> {
    expect_len(raw, 14)?;
    if !raw[12..].bytes().all(|b| b.is_ascii_digit()) {
        return Err("Os dois últimos caracteres devem ser números.".into());
    }
    if same_digits(raw) {
        return Err("Sequências de um só dígito não são CNPJs válidos.".into());
    }
    let expected = with_digit(with_digit(raw[..12].into(), 9), 9);
    ensure_suffix(raw, &expected, 2)?;
    let numeric = raw.bytes().all(|b| b.is_ascii_digit());
    Ok(format!(
        "CNPJ válido, formato {}.",
        if numeric { "numérico" } else { "alfanumérico" }
    ))
}

pub fn pis() -> String {
    with_digit(format!("1{}", random_digits(9)), 9)
}

/// Regra: "Algoritmos Aplicativo de carga SIB-XML", ANS, item 7.
pub fn check_pis(raw: &str) -> Result<String, String> {
    expect_digits(raw, 11)?;
    if same_digits(raw) {
        return Err("Sequências de um só dígito não são válidas.".into());
    }
    ensure_suffix(raw, &with_digit(raw[..10].into(), 9), 1)?;
    Ok("PIS/PASEP/NIT válido.".into())
}

pub fn titulo(uf: &Uf) -> String {
    loop {
        let base = format!("{}{:02}", random_digits(8), uf.titulo);
        let [digits, alternative] = titulo_digits(&base);
        // Fica só com os números em que todas as implementações concordam.
        if digits == alternative {
            return base + &digits;
        }
    }
}

/// Estrutura: Resolução TSE 23.659/2021, art. 36. Ela não traz os pesos nem a exceção de SP e MG
/// (resto 0 vira 1), que existe em parte dos validadores; por isso as duas formas são aceitas.
pub fn check_titulo(raw: &str) -> Result<String, String> {
    expect_digits(raw, 12)?;
    let code: u8 = raw[8..10].parse().unwrap();
    let state = match uf::ALL.iter().find(|u| u.titulo == code) {
        Some(uf) => uf.sigla,
        None if code == 28 => "exterior",
        None => return Err(format!("O código de estado {code:02} não existe.")),
    };
    let accepted = titulo_digits(&raw[..10]);
    if !accepted.iter().any(|d| d == &raw[10..]) {
        return Err(wrong_digit(&accepted[0]));
    }
    Ok(format!("Título válido, emitido em: {state}."))
}

fn titulo_digits(base: &str) -> [String; 2] {
    let v = values(base);
    let sp_or_mg = v[8] == 0 && matches!(v[9], 1 | 2);
    [false, sp_or_mg].map(|zero_becomes_one| {
        let digit = |sum: u32| match sum % 11 {
            10 => 0,
            0 if zero_becomes_one => 1,
            r => r,
        };
        let first = digit(v[..8].iter().zip(2..).map(|(d, w)| d * w).sum());
        format!("{first}{}", digit(v[8] * 7 + v[9] * 8 + first * 9))
    })
}

fn ensure_suffix(raw: &str, expected: &str, len: usize) -> Result<(), String> {
    if raw == expected {
        Ok(())
    } else {
        Err(wrong_digit(&expected[expected.len() - len..]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::br::mod11;

    #[test]
    fn cnpj_matches_receita_federal_examples() {
        for cnpj in [
            "12ABC34501DE35",
            "AA345678000A29",
            "12345678000A08",
            "12345678000195",
        ] {
            assert!(check_cnpj(cnpj).is_ok(), "{cnpj}");
        }
        // Exemplo 1 da pergunta 23 sai com dígito 29 no documento, mas o cálculo do próprio documento dá 86.
        assert!(check_cnpj("AA345678000329").unwrap_err().contains("86"));
    }

    #[test]
    fn cpf_edge_cases() {
        assert!(check_cpf("12345678909").is_ok()); // 1º dígito com resto 1, que vira 0
        assert!(check_cpf("11111111111").is_err());
        assert!(check_cpf("12345678900").unwrap_err().contains("09"));
        assert!(check_cpf("1234567890").unwrap_err().contains("tem 10"));
    }

    #[test]
    fn cnpj_rejects_letters_in_the_check_digits() {
        assert!(check_cnpj("12ABC34501DEA5").is_err());
        assert!(check_cnpj("00000000000000").is_err());
    }

    #[test]
    fn pis_weights_follow_the_ans_rule() {
        // 1*3 + 2*2 = 7; 11 - 7 = 4
        assert!(check_pis("12000000004").is_ok());
        // resto 1: 11 - 1 = 10, que vira 0 (4*3 = 12)
        assert!(check_pis("40000000000").is_ok());
    }

    #[test]
    fn titulo_matches_published_example_and_accepts_both_sp_rules() {
        // Exemplo resolvido no TCC de Marcos Lopes de Farias, IFPB, seção 3.2.6.
        assert!(check_titulo("102385010671").unwrap().contains("PR"));
        // Soma 0 em São Paulo: "0" + 8 -> resto 8, ou "1" + 17 -> resto 6.
        assert_eq!(titulo_digits("0000000001"), ["08", "16"]);
        assert!(check_titulo("000000000108").is_ok() && check_titulo("000000000116").is_ok());
        assert!(check_titulo("102385019971").unwrap_err().contains("99"));
    }

    #[test]
    fn mod11_turns_remainders_0_and_1_into_zero() {
        assert_eq!((mod11("0", 9), mod11("6", 9), mod11("1", 9)), (0, 0, 9));
    }
}
