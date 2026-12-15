use base64::{Engine, engine::general_purpose::STANDARD};
use hmac::{KeyInit, Mac, SimpleHmac};
use md5::Md5;
use serde::Serialize;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512, digest::block_api::BlockSizeUser};

#[derive(Debug, Serialize)]
pub struct Hashes {
    pub md5: String,
    pub sha1: String,
    pub sha256: String,
    pub sha512: String,
}

/// Calcula os hashes do texto em UTF-8. Com chave, calcula o HMAC de cada um.
pub fn all(text: &str, key: &str, base64: bool) -> Hashes {
    let encode = |bytes: Vec<u8>| {
        if base64 {
            STANDARD.encode(bytes)
        } else {
            hex::encode(bytes)
        }
    };
    Hashes {
        md5: encode(one::<Md5>(text, key)),
        sha1: encode(one::<Sha1>(text, key)),
        sha256: encode(one::<Sha256>(text, key)),
        sha512: encode(one::<Sha512>(text, key)),
    }
}

fn one<D: Digest + BlockSizeUser + Clone>(text: &str, key: &str) -> Vec<u8> {
    if key.is_empty() {
        return D::digest(text).to_vec();
    }
    let mut mac =
        SimpleHmac::<D>::new_from_slice(key.as_bytes()).expect("o HMAC aceita chave de qualquer tamanho");
    mac.update(text.as_bytes());
    mac.finalize().into_bytes().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Vetores de "abc" da RFC 1321 e da FIPS 180-4.
    #[test]
    fn matches_published_vectors() {
        let h = all("abc", "", false);
        assert_eq!(h.md5, "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(h.sha1, "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            h.sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            h.sha512,
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a\
             2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
    }

    // Vetores com a chave "Jefe" da RFC 2104, RFC 2202 e RFC 4231.
    #[test]
    fn matches_published_hmac_vectors() {
        let h = all("what do ya want for nothing?", "Jefe", false);
        assert_eq!(h.md5, "750c783e6ab0b503eaa86e310a5db738");
        assert_eq!(h.sha1, "effcdf6ae5eb2fa2d27416d5f184df9c259a7c79");
        assert_eq!(
            h.sha256,
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        assert_eq!(
            h.sha512,
            "164b7a7bfcf819e2e395fbe73b56e0a387bd64222e831fd610270cd7ea250554\
             9758bf75c05a994a6d034f65f8f0e6fdcaeab1a34d4a6b4b636e070a38bce737"
        );
        assert_eq!(all("abc", "", true).md5, "kAFQmDzST7DWlj99KOF/cg==");
    }
}
