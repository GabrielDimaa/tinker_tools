# Tinker Tools

Canivete suíço local para desenvolvedores. O que você cola fica na sua máquina.

**Hoje:** UUID, hash, Base64, JWT, JSON e SQL, com busca rápida por `Ctrl+K`.

## Desenvolver

Precisa de Node 22.18+, Rust e os [pré-requisitos do Tauri](https://v2.tauri.app/start/prerequisites/).

| Comando | O que faz |
|---|---|
| `npm install` | Instala as dependências |
| `npm run app` | Abre o app em modo de desenvolvimento |
| `npm test` e `cargo test` | Rodam os testes |
| `npm run app:build` | Gera o instalador em `target/release/bundle` |

## Criar uma ferramenta

1. Escreva a lógica com testes em `crates/core/src`.
2. Exponha um comando em `src-tauri/src/commands.rs` e registre em `main.rs`.
3. Crie a tela em `src/tools` e inclua em `src/tools/index.ts`. O menu e a busca leem essa lista.

## Planejado

- Dados brasileiros (gerar, validar, formatar) e comparador de payloads
- MockServer com log, reenvio e URL pública por túnel
- Início com diário de commits e pull requests

## Licença

MIT
