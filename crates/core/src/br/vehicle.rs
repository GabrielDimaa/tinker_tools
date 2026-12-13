//! CNH, RENAVAM e placa.
use super::{expect_digits, expect_len, random_digits, same_digits, values, with_digit, wrong_digit};

pub fn cnh() -> String {
    loop {
        let base = random_digits(9);
        let digits = cnh_digits(&base);
        // Fica só com os números em que todas as implementações concordam.
        if !same_digits(&base) && digits[0] == digits[1] {
            return format!("{base}{}", digits[0]);
        }
    }
}

/// A Resolução Contran 886/2021 só cita "módulo 11"; a rotina é a usada pelos validadores públicos.
/// Eles divergem quando o primeiro resto é 10, então as duas formas são aceitas.
pub fn check_cnh(raw: &str) -> Result<String, String> {
    expect_digits(raw, 11)?;
    if same_digits(raw) {
        return Err("Sequências de um só dígito não são CNHs válidas.".into());
    }
    let accepted = cnh_digits(&raw[..9]);
    if !accepted.iter().any(|d| d == &raw[9..]) {
        return Err(wrong_digit(&accepted[0]));
    }
    Ok("CNH válida.".into())
}

fn cnh_digits(base: &str) -> [String; 2] {
    let v = values(base);
    let first = v.iter().zip((1..=9).rev()).map(|(d, w)| d * w).sum::<u32>() % 11;
    let second = v.iter().zip(1..).map(|(d, w)| d * w).sum::<u32>() % 11;
    if first < 10 {
        let digits = format!("{first}{}", second % 10);
        return [digits.clone(), digits];
    }
    // Primeiro resto 10: o dígito vira 0 e o segundo tem desconto de 2.
    let discounted = (second + 9) % 11 % 10;
    [
        format!("0{discounted}"),
        format!("0{}", if second == 10 { 0 } else { discounted }),
    ]
}

pub fn renavam() -> String {
    loop {
        let renavam = with_digit(random_digits(10), 9);
        if !same_digits(&renavam) {
            return renavam;
        }
    }
}

pub fn check_renavam(raw: &str) -> Result<String, String> {
    expect_digits(raw, 11)?;
    if same_digits(raw) {
        return Err("Sequências de um só dígito não são válidas.".into());
    }
    let expected = with_digit(raw[..10].into(), 9);
    if raw != expected {
        return Err(wrong_digit(&expected[10..]));
    }
    Ok("RENAVAM válido.".into())
}

pub fn placa(old: bool) -> String {
    let letter = || fastrand::uppercase();
    let fifth = if old { fastrand::digit(10) } else { letter() };
    format!(
        "{}{}{}{}{fifth}{}",
        letter(),
        letter(),
        letter(),
        fastrand::digit(10),
        random_digits(2)
    )
}

/// A conversão troca o segundo número por uma letra, de 0 = A até 9 = J (Resolução Contran 729/2018).
pub fn check_placa(raw: &str) -> Result<String, String> {
    expect_len(raw, 7)?;
    let b = raw.as_bytes();
    let shape =
        b[..3].iter().all(u8::is_ascii_alphabetic) && [3, 5, 6].iter().all(|i| b[*i].is_ascii_digit());
    if !shape {
        return Err("O formato deve ser ABC1234 (antiga) ou ABC1D23 (Mercosul).".into());
    }
    if b[4].is_ascii_digit() {
        let letter = char::from(b[4] - b'0' + b'A');
        return Ok(format!(
            "Placa antiga. No padrão Mercosul: {}{letter}{}.",
            &raw[..4],
            &raw[5..]
        ));
    }
    Ok(match b[4] {
        l @ b'A'..=b'J' => {
            format!(
                "Placa Mercosul. Se veio de uma antiga, era {}-{}{}{}.",
                &raw[..3],
                &raw[3..4],
                l - b'A',
                &raw[5..]
            )
        }
        _ => "Placa Mercosul, sem equivalente antiga.".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Números de teste do projeto validate-docbr.
    #[test]
    fn cnh_matches_public_test_numbers() {
        for cnh in ["65821310502", "10764125809", "77625261946"] {
            assert!(check_cnh(cnh).is_ok(), "{cnh}");
        }
        for cnh in ["00000000000", "78623161668", "01234567891"] {
            assert!(check_cnh(cnh).is_err(), "{cnh}");
        }
    }

    #[test]
    fn cnh_accepts_both_rules_when_the_first_remainder_is_10() {
        // 1º resto: 1*9 + 1*1 = 10. 2º: 1*1 + 1*9 = 10 -> 8 com desconto, ou 0 direto.
        assert_eq!(cnh_digits("100000001"), ["08", "00"]);
    }

    #[test]
    fn renavam_weights() {
        // 1*3 = 3; 11 - 3 = 8
        assert!(check_renavam("10000000008").is_ok());
        assert!(check_renavam("10000000007").unwrap_err().contains('8'));
    }

    #[test]
    fn plates_convert_between_formats() {
        assert!(check_placa("CBA4321").unwrap().contains("CBA4D21"));
        assert!(check_placa("CBA4D21").unwrap().contains("CBA-4321"));
        assert!(check_placa("ABC1Z23").unwrap().contains("sem equivalente"));
        assert!(check_placa("AB11234").is_err());
    }
}
