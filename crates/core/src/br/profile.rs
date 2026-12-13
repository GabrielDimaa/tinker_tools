//! Pessoa e empresa fictícias, com endereço, CEP e DDD da mesma capital.
use super::{
    Doc, contact, documents, ie, mask, random_digits,
    uf::{self, Uf},
    vehicle,
};
use crate::date;
use std::collections::HashSet;

type Field = (&'static str, String);

const FIRST: [&str; 24] = [
    "Ana", "Beatriz", "Bruno", "Caio", "Camila", "Carlos", "Cecília", "Daniel", "Eduarda", "Felipe",
    "Gustavo", "Helena", "Igor", "João", "Júlia", "Larissa", "Lucas", "Marina", "Mateus", "Otávio", "Paula",
    "Rafael", "Sofia", "Vitória",
];
const LAST: [&str; 20] = [
    "Almeida", "Araújo", "Barbosa", "Cardoso", "Carvalho", "Costa", "Dias", "Ferreira", "Gomes", "Lima",
    "Martins", "Melo", "Moreira", "Nunes", "Oliveira", "Pereira", "Ribeiro", "Rocha", "Santos", "Teixeira",
];
const STREETS: [&str; 10] = [
    "Rua das Flores",
    "Rua Sete de Setembro",
    "Rua XV de Novembro",
    "Avenida Brasil",
    "Rua das Palmeiras",
    "Avenida Independência",
    "Rua São José",
    "Rua Tiradentes",
    "Avenida Central",
    "Rua Santos Dumont",
];
const DISTRICTS: [&str; 6] = [
    "Centro",
    "Jardim América",
    "Vila Nova",
    "Boa Vista",
    "Santo Antônio",
    "São José",
];
const BUSINESSES: [(&str, &str); 8] = [
    ("Comércio de Alimentos", "Mercado"),
    ("Tecnologia", "Tech"),
    ("Transportes", "Log"),
    ("Materiais de Construção", "Constrói"),
    ("Serviços Contábeis", "Contábil"),
    ("Confecções", "Modas"),
    ("Distribuidora de Peças", "Peças"),
    ("Funilaria e Reparos", "Reparos"),
];

pub fn person(uf: &str) -> Result<Vec<Field>, String> {
    let uf = pick_uf(uf)?;
    let (first, middle, last) = (pick(&FIRST), pick(&LAST), pick(&LAST));
    let (year, ..) = date::today();
    let cpf = documents::cpf();
    let mut fields = vec![
        ("Nome", format!("{first} {middle} {last}")),
        ("CPF", mask(Doc::Cpf, "", &cpf)),
        ("Nascimento", random_date(year - 75, year - 19)),
        (
            "Nome da mãe",
            format!(
                "{} {middle}",
                pick(&["Aparecida", "Cláudia", "Fernanda", "Márcia", "Regina", "Sandra"])
            ),
        ),
        ("PIS", mask(Doc::Pis, "", &documents::pis())),
        ("CNH", vehicle::cnh()),
        ("Título de eleitor", mask(Doc::Titulo, "", &documents::titulo(uf))),
        ("E-mail", email(first, last)),
        (
            "Celular",
            mask(Doc::Telefone, "", &contact::phone_in(uf.ddd, false)),
        ),
    ];
    fields.extend(address(uf));
    Ok(fields)
}

pub fn company(uf: &str) -> Result<Vec<Field>, String> {
    let uf = pick_uf(uf)?;
    let name = pick(&LAST);
    let (activity, short) = BUSINESSES[fastrand::usize(..BUSINESSES.len())];
    let (year, ..) = date::today();
    let mut fields = vec![
        ("Razão social", format!("{name} {activity} Ltda")),
        ("Nome fantasia", format!("{name} {short}")),
        ("CNPJ", mask(Doc::Cnpj, "", &documents::cnpj(false))),
        ("Inscrição estadual", mask(Doc::Ie, uf.sigla, &ie::generate(uf))),
        ("Abertura", random_date(year - 30, year - 1)),
        (
            "E-mail",
            format!("contato@{}-{}.example.com", slug(name), slug(short)),
        ),
        (
            "Telefone",
            mask(Doc::Telefone, "", &contact::phone_in(uf.ddd, true)),
        ),
    ];
    fields.extend(address(uf));
    Ok(fields)
}

/// Sem repetição, porque cadastros costumam exigir e-mail único.
pub fn emails(count: u32) -> Result<Vec<String>, String> {
    crate::check_count(count)?;
    let mut emails = HashSet::new();
    while emails.len() < count as usize {
        emails.insert(email(pick(&FIRST), pick(&LAST)));
    }
    Ok(emails.into_iter().collect())
}

/// O domínio example.com é reservado para exemplos (RFC 2606): nenhuma mensagem chega a alguém.
fn email(first: &str, last: &str) -> String {
    format!("{}.{}{}@example.com", slug(first), slug(last), random_digits(4))
}

fn address(uf: &Uf) -> Vec<Field> {
    vec![
        ("CEP", mask(Doc::Cep, "", &uf::cep(uf.capital_cep))),
        ("Logradouro", pick(&STREETS).into()),
        ("Número", fastrand::u32(1..3000).to_string()),
        ("Bairro", pick(&DISTRICTS).into()),
        ("Cidade", uf.capital.into()),
        ("UF", uf.sigla.into()),
    ]
}

fn pick_uf(uf: &str) -> Result<&'static Uf, String> {
    if uf.is_empty() {
        Ok(uf::random())
    } else {
        uf::by_sigla(uf)
    }
}

fn pick(options: &[&'static str]) -> &'static str {
    fastrand::choice(options).unwrap()
}

/// Dia até 28, para existir em qualquer mês.
fn random_date(from: i64, to: i64) -> String {
    format!(
        "{:02}/{:02}/{}",
        fastrand::u8(1..=28),
        fastrand::u8(1..=12),
        fastrand::i64(from..=to)
    )
}

/// Minúsculas sem acento, o suficiente para os nomes das listas acima.
fn slug(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'ã' | 'â' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::br::check;

    #[test]
    fn emails_are_unique_and_plain() {
        let emails = emails(1000).unwrap();
        assert_eq!(emails.iter().collect::<HashSet<_>>().len(), 1000);
        assert!(
            emails
                .iter()
                .all(|e| e.is_ascii() && e.ends_with("@example.com") && !e.contains(' '))
        );
        assert!(super::emails(0).is_err());
    }

    #[test]
    fn profiles_have_valid_documents_and_coherent_addresses() {
        for _ in 0..200 {
            for (fields, email) in [
                (person("SC").unwrap(), "@example.com"),
                (company("SC").unwrap(), ".example.com"),
            ] {
                let get = |name| fields.iter().find(|(n, _)| *n == name).map(|(_, v)| v.as_str());
                for (name, doc) in [
                    ("CPF", Doc::Cpf),
                    ("CNPJ", Doc::Cnpj),
                    ("PIS", Doc::Pis),
                    ("CNH", Doc::Cnh),
                    ("CEP", Doc::Cep),
                    ("Celular", Doc::Telefone),
                    ("Telefone", Doc::Telefone),
                    ("Inscrição estadual", Doc::Ie),
                ] {
                    assert!(
                        get(name).is_none_or(|v| check(doc, "SC", v).valid),
                        "{name} {:?}",
                        get(name)
                    );
                }
                assert_eq!((get("Cidade"), get("UF")), (Some("Florianópolis"), Some("SC")));
                let address = get("E-mail").unwrap();
                assert!(address.is_ascii() && address.ends_with(email), "{address}");
            }
        }
        assert!(person("").is_ok() && person("XX").is_err());
    }
}
