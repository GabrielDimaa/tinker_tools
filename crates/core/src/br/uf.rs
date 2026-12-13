//! Estados: códigos do IBGE e do TSE, faixas de CEP e dados da capital.
use super::expect_digits;

type Range = (u32, u32);

pub struct Uf {
    pub sigla: &'static str,
    pub ibge: u8,
    /// Código no título de eleitor (Resolução TSE 23.659/2021, art. 36).
    pub titulo: u8,
    /// Faixas pelos cinco primeiros dígitos do CEP.
    pub ceps: &'static [Range],
    pub capital: &'static str,
    /// Trecho da faixa da capital, para endereços coerentes.
    pub capital_cep: Range,
    pub ddd: u8,
}

macro_rules! ufs {
    ($($sigla:literal $ibge:literal $titulo:literal $ceps:expr, $capital:literal $cep:expr, $ddd:literal;)*) => {
        &[$(Uf { sigla: $sigla, ibge: $ibge, titulo: $titulo, ceps: &$ceps, capital: $capital, capital_cep: $cep, ddd: $ddd }),*]
    };
}

#[rustfmt::skip]
pub const ALL: &[Uf] = ufs! {
    "AC" 12 24 [(69900, 69999)], "Rio Branco" (69900, 69920), 68;
    "AL" 27 17 [(57000, 57999)], "Maceió" (57000, 57099), 82;
    "AM" 13 22 [(69000, 69299), (69400, 69899)], "Manaus" (69000, 69099), 92;
    "AP" 16 25 [(68900, 68999)], "Macapá" (68900, 68911), 96;
    "BA" 29 5 [(40000, 48999)], "Salvador" (40000, 41999), 71;
    "CE" 23 7 [(60000, 63999)], "Fortaleza" (60000, 60999), 85;
    "DF" 53 20 [(70000, 72799), (73000, 73699)], "Brasília" (70000, 70999), 61;
    "ES" 32 14 [(29000, 29999)], "Vitória" (29000, 29099), 27;
    "GO" 52 10 [(72800, 72999), (73700, 76799)], "Goiânia" (74000, 74894), 62;
    "MA" 21 11 [(65000, 65999)], "São Luís" (65000, 65099), 98;
    "MG" 31 2 [(30000, 39999)], "Belo Horizonte" (30000, 31999), 31;
    "MS" 50 19 [(79000, 79999)], "Campo Grande" (79000, 79129), 67;
    "MT" 51 18 [(78000, 78899)], "Cuiabá" (78000, 78099), 65;
    "PA" 15 13 [(66000, 68899)], "Belém" (66000, 66999), 91;
    "PB" 25 12 [(58000, 58999)], "João Pessoa" (58000, 58099), 83;
    "PE" 26 8 [(50000, 56999)], "Recife" (50000, 52999), 81;
    "PI" 22 15 [(64000, 64999)], "Teresina" (64000, 64099), 86;
    "PR" 41 6 [(80000, 87999)], "Curitiba" (80000, 82999), 41;
    "RJ" 33 3 [(20000, 28999)], "Rio de Janeiro" (20000, 23799), 21;
    "RN" 24 16 [(59000, 59999)], "Natal" (59000, 59099), 84;
    "RO" 11 23 [(76800, 76999)], "Porto Velho" (76800, 76834), 69;
    "RR" 14 26 [(69300, 69399)], "Boa Vista" (69300, 69339), 95;
    "RS" 43 4 [(90000, 99999)], "Porto Alegre" (90000, 91999), 51;
    "SC" 42 9 [(88000, 89999)], "Florianópolis" (88000, 88099), 48;
    "SE" 28 21 [(49000, 49999)], "Aracaju" (49000, 49099), 79;
    "SP" 35 1 [(1000, 19999)], "São Paulo" (1000, 5999), 11;
    "TO" 17 27 [(77000, 77999)], "Palmas" (77000, 77249), 63;
};

pub fn by_sigla(sigla: &str) -> Result<&'static Uf, String> {
    ALL.iter()
        .find(|u| u.sigla == sigla)
        .ok_or_else(|| format!("O estado {sigla} não existe."))
}

pub fn random() -> &'static Uf {
    &ALL[fastrand::usize(..ALL.len())]
}

pub fn cep((start, end): Range) -> String {
    format!("{:05}{:03}", fastrand::u32(start..=end), fastrand::u32(..1000))
}

pub fn check_cep(raw: &str) -> Result<String, String> {
    expect_digits(raw, 8)?;
    let prefix: u32 = raw[..5].parse().unwrap();
    ALL.iter()
        .find(|u| {
            u.ceps
                .iter()
                .any(|(start, end)| (*start..=*end).contains(&prefix))
        })
        .map(|u| {
            format!(
                "CEP na faixa do estado: {}. Offline, não dá para saber se ele existe.",
                u.sigla
            )
        })
        .ok_or_else(|| "Este CEP não está na faixa de nenhum estado.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn table_is_consistent() {
        assert_eq!(ALL.len(), 27);
        assert_eq!(ALL.iter().map(|u| u.ibge).collect::<HashSet<_>>().len(), 27);
        let mut codes: Vec<u8> = ALL.iter().map(|u| u.titulo).collect();
        codes.sort();
        assert_eq!(codes, (1..=27).collect::<Vec<_>>());

        let mut ranges: Vec<Range> = ALL.iter().flat_map(|u| u.ceps.iter().copied()).collect();
        ranges.sort();
        assert!(
            ranges.windows(2).all(|w| w[0].1 < w[1].0),
            "faixas de CEP sobrepostas"
        );
        for uf in ALL {
            let (start, end) = uf.capital_cep;
            assert!(uf.ceps.iter().any(|r| r.0 <= start && end <= r.1), "{}", uf.sigla);
        }
    }

    #[test]
    fn finds_the_state_of_a_cep() {
        assert!(check_cep("01310100").unwrap().contains("SP"));
        assert!(check_cep("69305000").unwrap().contains("RR"));
        assert!(check_cep("00999000").is_err());
    }
}
