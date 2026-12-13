//! Cartões de teste: números aleatórios que passam no Luhn. Cada gateway tem a própria lista de números aceitos.
use super::random_digits;

/// Prefixos dos cartões de teste mais comuns e o tamanho do número.
const TEST_CARDS: [(&str, &str, usize); 5] = [
    ("visa", "411111", 16),
    ("mastercard", "555555", 16),
    ("amex", "378282", 15),
    ("elo", "636368", 16),
    ("hipercard", "606282", 16),
];

pub fn generate(brand: &str) -> String {
    let (_, prefix, len) = TEST_CARDS
        .iter()
        .find(|(name, ..)| *name == brand)
        .unwrap_or(&TEST_CARDS[fastrand::usize(..5)]);
    let base = format!("{prefix}{}", random_digits(len - prefix.len() - 1));
    let digit = (10 - luhn(&format!("{base}0"))) % 10;
    format!("{base}{digit}")
}

pub fn check(raw: &str) -> Result<String, String> {
    if !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err("O número do cartão só tem números.".into());
    }
    if !(13..=19).contains(&raw.len()) {
        return Err(format!("Deveria ter de 13 a 19 dígitos, mas tem {}.", raw.len()));
    }
    if raw.bytes().all(|b| b == b'0') || luhn(raw) != 0 {
        return Err("Não passa no cálculo de Luhn.".into());
    }
    Ok(format!("Passa no Luhn. Bandeira: {}.", brand(raw)))
}

fn luhn(raw: &str) -> u32 {
    let sum: u32 = raw
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| {
            let d = u32::from(b - b'0') * (1 + i as u32 % 2);
            if d > 9 { d - 9 } else { d }
        })
        .sum();
    sum % 10
}

fn brand(raw: &str) -> &'static str {
    const ELO: [&str; 13] = [
        "4011", "438935", "451416", "457393", "457631", "457632", "504175", "5067", "5090", "627780",
        "636297", "636368", "650",
    ];
    let starts = |prefixes: &[&str]| prefixes.iter().any(|p| raw.starts_with(p));
    let first4: u32 = raw[..4].parse().unwrap();
    // Elo primeiro: parte das suas faixas fica dentro das da Visa.
    if starts(&ELO) {
        "Elo"
    } else if starts(&["606282", "3841"]) {
        "Hipercard"
    } else if starts(&["34", "37"]) {
        "American Express"
    } else if matches!(first4, 5100..=5599 | 2221..=2720) {
        "Mastercard"
    } else if starts(&["4"]) {
        "Visa"
    } else {
        "não identificada"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_public_test_cards() {
        for (number, brand) in [
            ("4111111111111111", "Visa"),
            ("5555555555554444", "Mastercard"),
            ("2223003122003222", "Mastercard"),
            ("378282246310005", "American Express"),
        ] {
            assert!(check(number).unwrap().contains(brand), "{number}");
        }
        assert!(check("4111111111111112").is_err());
    }
}
