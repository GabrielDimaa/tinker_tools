use md5::Md5;
use serde::Serialize;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};

#[derive(Debug, Serialize)]
pub struct Hashes {
    pub md5: String,
    pub sha1: String,
    pub sha256: String,
    pub sha512: String,
}

/// Calcula os hashes do texto em UTF-8.
pub fn all(text: &str) -> Hashes {
    Hashes {
        md5: hex::encode(Md5::digest(text)),
        sha1: hex::encode(Sha1::digest(text)),
        sha256: hex::encode(Sha256::digest(text)),
        sha512: hex::encode(Sha512::digest(text)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Vetores de "abc" da RFC 1321 e da FIPS 180-4.
    #[test]
    fn matches_published_vectors() {
        let h = all("abc");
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
}
