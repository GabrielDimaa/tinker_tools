//! Inscrição estadual das 27 UFs.
//!
//! Regras e exemplos: roteiros de crítica do Sintegra, um por estado, em
//! <http://www.sintegra.gov.br/Cad_Estados/cad_AC.html> (troque a sigla no endereço).
use super::{apply_mask, mod11, uf, values, with_digit, wrong_digit};

struct Rule {
    sigla: &'static str,
    /// Modelo para gerar: `#` é sorteado e os dígitos verificadores são recalculados.
    template: &'static str,
    /// Inícios aceitos; vazio quando o roteiro não limita.
    prefixes: &'static [&'static str],
    /// Uma máscara por tamanho aceito, com o tamanho atual primeiro.
    masks: &'static [&'static str],
}

macro_rules! rules {
    ($($sigla:literal $template:literal $prefixes:expr, $masks:expr;)*) => {
        &[$(Rule { sigla: $sigla, template: $template, prefixes: &$prefixes, masks: &$masks }),*]
    };
}

#[rustfmt::skip]
const RULES: &[Rule] = rules! {
    "AC" "01######00100" ["01"], ["##.###.###/###-##"];
    // O tipo de empresa (3º dígito) não é conferido: há inscrições reais fora da lista do roteiro.
    "AL" "240#####0" ["24"], ["#########"];
    "AM" "04######0" [], ["##.###.###-#"];
    "AP" "030#####0" ["03"], ["#########"];
    "BA" "1######00" [], ["#######-##", "######-##"];
    "CE" "06######0" [], ["########-#"];
    "DF" "07######00100" [], ["###########-##"];
    "ES" "08######0" [], ["########-#"];
    // 15 saiu do roteiro atual, mas ainda há inscrições antigas com ele.
    "GO" "20######0" ["10", "11", "15", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29"], ["##.###.###-#"];
    "MA" "12######0" ["12"], ["#########"];
    "MG" "062######0000" [], ["###.###.###/####"];
    "MS" "28######0" ["28", "50"], ["########-#"];
    // O oficial tem 11 dígitos; sem os zeros à esquerda o cálculo é o mesmo.
    "MT" "0013######0" [], ["##########-#", "########-#"];
    "PA" "15######0" ["15", "75", "76", "77", "78", "79"], ["########-#"];
    "PB" "16######0" [], ["########-#"];
    "PE" "0######00" [], ["#######-##", "##.#.###.#######-#"];
    "PI" "19######0" [], ["#########"];
    "PR" "90######00" [], ["###.#####-##"];
    "RJ" "7######0" [], ["##.###.##-#"];
    "RN" "20######0" ["20"], ["##.###.###-#", "##.#.###.###-#"];
    "RO" "00000000#####0" [], ["#############-#", "###.#####-#"];
    "RR" "24######0" ["24"], ["########-#"];
    "RS" "096######0" [], ["###/#######"];
    "SC" "25######0" [], ["###.###.###"];
    "SE" "27######0" [], ["########-#"];
    "SP" "1##########0" [], ["###.###.###.###", "#-########.#/###"];
    // O roteiro só descreve 11 dígitos; as inscrições atuais têm 9, sem o tipo (3º e 4º).
    "TO" "29######0" [], ["##.###.###-#", "## ## ######-#"];
};

fn rule(sigla: &str) -> Result<&'static Rule, String> {
    RULES
        .iter()
        .find(|r| r.sigla == sigla)
        .ok_or_else(|| format!("O estado {sigla} não existe."))
}

pub fn generate(uf: &uf::Uf) -> String {
    let rule = rule(uf.sigla).expect("todo estado tem regra");
    let draft: String = rule
        .template
        .chars()
        .map(|c| if c == '#' { fastrand::digit(10) } else { c })
        .collect();
    expected(rule.sigla, &draft)
}

/// Sem estado, diz em quais deles o número passa.
pub fn check(sigla: &str, raw: &str) -> Result<String, String> {
    if !sigla.is_empty() {
        return check_rule(rule(sigla)?, raw).map(|()| format!("Inscrição estadual válida: {sigla}."));
    }
    let matches: Vec<&str> = RULES
        .iter()
        .filter(|r| check_rule(r, raw).is_ok())
        .map(|r| r.sigla)
        .collect();
    if matches.is_empty() {
        return Err("Não passa no cálculo de nenhum estado.".into());
    }
    Ok(format!("Passa no cálculo de: {}.", matches.join(", ")))
}

pub fn mask(sigla: &str, raw: &str) -> String {
    let masks = rule(sigla).map_or(&[][..], |r| r.masks);
    masks
        .iter()
        .map(|m| apply_mask(m, raw))
        .find(|m| !m.is_empty())
        .unwrap_or_default()
}

fn check_rule(rule: &Rule, raw: &str) -> Result<(), String> {
    let rural = rule.sigla == "SP" && raw.starts_with('P');
    if !raw[usize::from(rural)..].bytes().all(|b| b.is_ascii_digit()) {
        return Err("A inscrição só tem números.".into());
    }
    let sizes: Vec<usize> = rule.masks.iter().map(|m| m.matches('#').count()).collect();
    if !sizes.contains(&raw.len()) || (rule.sigla == "SP" && rural != (raw.len() == 13)) {
        let sizes: Vec<String> = sizes.iter().map(ToString::to_string).collect();
        return Err(match rule.sigla {
            "SP" => "Deveria ter 12 números, ou P e 12 números para produtor rural.".into(),
            _ => format!(
                "Deveria ter {} dígitos, mas tem {}.",
                sizes.join(" ou "),
                raw.len()
            ),
        });
    }
    if !rule.prefixes.is_empty() && !rule.prefixes.iter().any(|p| raw.starts_with(p)) {
        return Err(format!(
            "Em {}, deveria começar com {}.",
            rule.sigla,
            rule.prefixes.join(", ")
        ));
    }
    if rule.sigla == "TO" && raw.len() == 11 && !["01", "02", "03", "99"].contains(&&raw[2..4]) {
        return Err("O 3º e o 4º dígitos deveriam ser 01, 02, 03 ou 99.".into());
    }
    let expected = expected(rule.sigla, raw);
    if raw == expected || is_old_goias(rule.sigla, raw) {
        return Ok(());
    }
    // Mostra o número inteiro porque em São Paulo os dígitos não ficam juntos no fim.
    Err(wrong_digit(format!("o de {}", mask(rule.sigla, &expected))))
}

/// Exceção que saiu do roteiro atual, mas vale para inscrições antigas (biblioteca gammasoft/ie).
fn is_old_goias(sigla: &str, raw: &str) -> bool {
    sigla == "GO"
        && raw.ends_with('1')
        && (raw.starts_with("11094402")
            || (("10103105"..="10119997").contains(&&raw[..8]) && weighted(&raw[..8], 2..=9) % 11 == 1))
}

/// O mesmo número com os dígitos verificadores certos. `raw` já deve ter um tamanho aceito.
fn expected(sigla: &str, raw: &str) -> String {
    let one = |max_weight| with_digit(raw[..raw.len() - 1].into(), max_weight);
    let two = |max_weight| with_digit(with_digit(raw[..raw.len() - 2].into(), max_weight), max_weight);
    match (sigla, raw.len()) {
        ("AC" | "DF", _) | ("PE", 9) => two(9),
        ("PR", _) => two(7),
        ("RJ", _) => one(7),
        ("RN", 10) => one(10),
        ("AP", _) => amapa(raw),
        ("BA", _) => bahia(raw),
        ("MG", _) => minas(raw),
        ("PE", _) => {
            let sum: u32 = values(&raw[..13])
                .iter()
                .rev()
                .zip((2..=9).chain(1..))
                .map(|(v, w)| v * w)
                .sum();
            format!("{}{}", &raw[..13], (11 - sum % 11) % 10)
        }
        ("RO", len) => {
            // No formato antigo, os três primeiros dígitos são o município e ficam fora da conta.
            let start = if len == 9 { 3 } else { 0 };
            let sum = weighted(&raw[start..len - 1], 2..=9);
            format!("{}{}", &raw[..len - 1], (11 - sum % 11) % 10)
        }
        ("RR", _) => {
            let sum: u32 = values(&raw[..8]).iter().zip(1..).map(|(v, w)| v * w).sum();
            format!("{}{}", &raw[..8], sum % 9)
        }
        ("SP", 13) => format!("{}{}{}", &raw[..9], sao_paulo_digit(&raw[1..9]), &raw[10..]),
        ("SP", _) => {
            let base = format!("{}{}{}", &raw[..8], sao_paulo_digit(&raw[..8]), &raw[9..11]);
            let digit = weighted(&base, 2..=10) % 11 % 10;
            base + &digit.to_string()
        }
        ("TO", 11) => format!(
            "{}{}",
            &raw[..10],
            mod11(&format!("{}{}", &raw[..2], &raw[4..10]), 9)
        ),
        _ => one(9),
    }
}

/// Soma com pesos da direita para a esquerda, em ciclo.
fn weighted(raw: &str, weights: std::ops::RangeInclusive<u32>) -> u32 {
    values(raw)
        .iter()
        .rev()
        .zip(weights.cycle())
        .map(|(v, w)| v * w)
        .sum()
}

fn amapa(raw: &str) -> String {
    let (extra, when_eleven) = match raw[..8].parse().unwrap_or(0) {
        3_000_001..=3_017_000 => (5, 0),
        3_017_001..=3_019_022 => (9, 1),
        _ => (0, 0),
    };
    let digit = match 11 - (extra + weighted(&raw[..8], 2..=9)) % 11 {
        10 => 0,
        11 => when_eleven,
        d => d,
    };
    format!("{}{digit}", &raw[..8])
}

/// O segundo dígito é calculado antes do primeiro, e o módulo depende de um dígito da inscrição.
fn bahia(raw: &str) -> String {
    let base = &raw[..raw.len() - 2];
    let modulo_11 = matches!(raw.as_bytes()[raw.len() - 8], b'6' | b'7' | b'9');
    let digit = |s: &str| {
        if modulo_11 {
            mod11(s, 9)
        } else {
            (10 - weighted(s, 2..=9) % 10) % 10
        }
    };
    let second = digit(base);
    format!("{base}{}{second}", digit(&format!("{base}{second}")))
}

fn minas(raw: &str) -> String {
    let padded = format!("{}0{}", &raw[..3], &raw[3..11]);
    let sum: u32 = values(&padded)
        .iter()
        .zip([1, 2].into_iter().cycle())
        .map(|(v, w)| v * w / 10 + v * w % 10)
        .sum();
    with_digit(format!("{}{}", &raw[..11], (10 - sum % 10) % 10), 11)
}

fn sao_paulo_digit(base: &str) -> u32 {
    values(base)
        .iter()
        .zip([1, 3, 4, 5, 6, 7, 8, 10])
        .map(|(v, w)| v * w)
        .sum::<u32>()
        % 11
        % 10
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::br::{self, Doc};

    fn valid(sigla: &str, text: &str) -> bool {
        br::check(Doc::Ie, sigla, text).valid
    }

    /// Exemplos dos roteiros do Sintegra. ES e RJ não trazem número completo.
    #[test]
    fn matches_sintegra_examples() {
        for (sigla, examples) in [
            ("AC", "01.004.823/001-12"),
            ("AL", "240000048"),
            ("AP", "030123459"),
            ("BA", "123456-63 612345-57 1000003-06"),
            ("CE", "06000001-5"),
            ("DF", "07300001001-09"),
            ("GO", "10.987.654-7"),
            ("MA", "120000385"),
            ("MG", "062.307.904/0081"),
            ("MT", "0013000001-9 13000001-9"),
            ("PA", "15999999-5 75000002-3"),
            ("PB", "06000001-5"),
            ("PE", "0321418-40 18.1.001.0000004-9"),
            ("PI", "012345679"),
            ("PR", "123.45678-50"),
            ("RN", "20.040.040-1 20.0.040.040-0"),
            ("RO", "101.62521-3 0000000062521-3"),
            (
                "RR",
                "24006628-1 24001755-6 24003429-0 24001360-3 24008266-8 24006153-6 24007356-2 24005467-4",
            ),
            ("RS", "224/3658792"),
            ("SC", "251.040.852"),
            ("SE", "27123456-3"),
            ("SP", "110.042.490.114 P-01100424.3/002"),
            ("TO", "29010227836"),
        ] {
            for text in examples.split(' ') {
                let result = br::check(Doc::Ie, sigla, text);
                assert!(result.valid, "{sigla} {text}: {}", result.message);
            }
        }
    }

    /// Números de teste da biblioteca gammasoft/ie, para o que o roteiro não exemplifica.
    #[test]
    fn matches_third_party_examples() {
        assert!(valid("AM", "041458710"));
        assert!(valid("AL", "242258174"));
    }

    #[test]
    fn rare_branches_follow_the_official_text() {
        // RO: resto 0 vira 11 - 10 = 1, e resto 1 vira 0.
        assert!(expected("RO", "00000000000000").ends_with('1'));
        assert!(expected("RO", "00000000000060").ends_with('0'));
        // AP: somas conferidas à mão, uma por faixa; a segunda e a terceira dão diferença 11.
        for ie in ["030170007", "030160060", "030170101", "030190231"] {
            assert!(valid("AP", ie), "{ie}");
        }
        // GO: 10103105 a 10119997 aceita 1 quando o resto é 1.
        let old = (10_103_105..10_119_997)
            .map(|n| n.to_string())
            .find(|n| weighted(n, 2..=9) % 11 == 1);
        let old = old.unwrap();
        assert!(valid("GO", &format!("{old}0")) && valid("GO", &format!("{old}1")));
        assert!(!valid("GO", &format!("{old}2")));
    }

    #[test]
    fn every_state_generates_valid_numbers_and_notices_wrong_digits() {
        assert_eq!(RULES.len(), uf::ALL.len());
        for uf in uf::ALL {
            for _ in 0..300 {
                let raw = generate(uf);
                let result = br::check(Doc::Ie, uf.sigla, &raw);
                assert!(result.valid, "{} {raw}: {}", uf.sigla, result.message);
                assert!(br::check(Doc::Ie, "", &raw).message.contains(uf.sigla));
                assert_eq!(br::check(Doc::Ie, uf.sigla, &result.masked).raw, raw);
                let last = (raw.as_bytes()[raw.len() - 1] - b'0' + 1) % 10;
                assert!(
                    !valid(uf.sigla, &format!("{}{last}", &raw[..raw.len() - 1])),
                    "{} {raw}",
                    uf.sigla
                );
            }
        }
    }

    #[test]
    fn explains_errors_without_panicking() {
        let message = |sigla, text| br::check(Doc::Ie, sigla, text).message;
        assert!(message("SP", "110.042.490.115").contains("110.042.490.114"));
        assert!(message("MA", "130000385").contains("começar com 12"));
        assert!(message("PE", "123").contains("9 ou 14"));
        assert!(message("XX", "123").contains("não existe"));
        for uf in uf::ALL {
            for text in [
                "",
                "P",
                "ç",
                "P123",
                "1234567890123",
                "P12345678901P",
                "ABCDEFGHI",
            ] {
                assert!(!valid(uf.sigla, text), "{} {text}", uf.sigla);
            }
        }
        assert!(!valid("", "") && !valid("", "P"));
    }
}
