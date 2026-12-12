use base64::{
    Engine, alphabet,
    engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig},
    prelude::{BASE64_STANDARD, BASE64_URL_SAFE_NO_PAD},
};

const LENIENT: GeneralPurpose = GeneralPurpose::new(
    &alphabet::STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_allow_trailing_bits(true)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

pub fn encode(text: &str, url_safe: bool) -> String {
    if url_safe {
        BASE64_URL_SAFE_NO_PAD.encode(text)
    } else {
        BASE64_STANDARD.encode(text)
    }
}

/// Aceita os alfabetos padrão e URL-safe, com ou sem padding e quebras de linha.
pub(crate) fn decode_bytes(text: &str) -> Result<Vec<u8>, String> {
    let normalized: String = text
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '-' => '+',
            '_' => '/',
            c => c,
        })
        .collect();
    LENIENT
        .decode(normalized)
        .map_err(|_| "O texto não é um Base64 válido.".to_string())
}

pub fn decode(text: &str) -> Result<String, String> {
    String::from_utf8(decode_bytes(text)?)
        .map_err(|_| "O Base64 é válido, mas o conteúdo é binário, não texto UTF-8.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_text_with_accents_and_emoji() {
        for text in ["", "a", "ação 🔧", "<<???>>"] {
            for url_safe in [false, true] {
                assert_eq!(decode(&encode(text, url_safe)).unwrap(), text);
            }
        }
    }

    #[test]
    fn encodes_each_alphabet() {
        assert_eq!(encode("<<???>>", false), "PDw/Pz8+Pg==");
        assert_eq!(encode("<<???>>", true), "PDw_Pz8-Pg");
    }

    #[test]
    fn decodes_wrapped_and_unpadded_input() {
        assert_eq!(decode("PDw/\n Pz8+Pg").unwrap(), "<<???>>");
    }

    #[test]
    fn explains_invalid_and_binary_input() {
        assert!(decode("%%%").unwrap_err().contains("não é um Base64"));
        assert!(decode("/w==").unwrap_err().contains("binário"));
    }
}
