use serde::Deserialize;
use uuid::Uuid;

pub const MAX_COUNT: u32 = 1000;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Version {
    V1,
    V4,
    V7,
    Nil,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Hyphenated,
    Simple,
    Upper,
    Braced,
}

pub fn generate(version: Version, format: Format, count: u32) -> Result<Vec<String>, String> {
    if !(1..=MAX_COUNT).contains(&count) {
        return Err(format!("A quantidade deve ficar entre 1 e {MAX_COUNT}."));
    }
    // Nó aleatório com o bit de multicast (RFC 9562), para não expor o MAC da máquina.
    let mut node = [0u8; 6];
    node.copy_from_slice(&Uuid::new_v4().as_bytes()[10..]);
    node[0] |= 1;

    Ok((0..count)
        .map(|_| {
            let id = match version {
                Version::V1 => Uuid::now_v1(&node),
                Version::V4 => Uuid::new_v4(),
                Version::V7 => Uuid::now_v7(),
                Version::Nil => Uuid::nil(),
            };
            match format {
                Format::Hyphenated => id.to_string(),
                Format::Simple => id.simple().to_string(),
                Format::Upper => id.to_string().to_uppercase(),
                Format::Braced => id.braced().to_string(),
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn generates_unique_ids_of_the_requested_version() {
        for (version, number) in [(Version::V1, 1), (Version::V4, 4), (Version::V7, 7)] {
            let ids = generate(version, Format::Hyphenated, MAX_COUNT).unwrap();
            assert_eq!(ids.iter().collect::<HashSet<_>>().len(), 1000);
            for id in ids {
                assert_eq!(Uuid::parse_str(&id).unwrap().get_version_num(), number);
            }
        }
    }

    #[test]
    fn v7_batch_is_sorted() {
        let ids = generate(Version::V7, Format::Hyphenated, 500).unwrap();
        assert!(ids.is_sorted());
    }

    #[test]
    fn applies_each_format() {
        let one = |f| generate(Version::Nil, f, 1).unwrap().remove(0);
        assert_eq!(one(Format::Hyphenated), "00000000-0000-0000-0000-000000000000");
        assert_eq!(one(Format::Simple), "0".repeat(32));
        assert_eq!(one(Format::Braced), "{00000000-0000-0000-0000-000000000000}");
        let upper = generate(Version::V4, Format::Upper, 1).unwrap().remove(0);
        assert_eq!(upper, upper.to_uppercase());
    }

    #[test]
    fn rejects_count_out_of_range() {
        assert!(generate(Version::V4, Format::Simple, 0).is_err());
        assert!(generate(Version::V4, Format::Simple, MAX_COUNT + 1).is_err());
    }
}
