# Tinker Tools

Canivete suíço local para desenvolvedores. O que você cola fica na sua máquina.

**Hoje:** Início com seus pull requests e commits, UUID, dados brasileiros (CPF, CNPJ alfanumérico, inscrição estadual, CNH, NF-e, telefone, e-mail e outros), hash, Base64, JWT, JSON, SQL, comparador de payloads e MockServer, com busca rápida por `Ctrl+K`.

## Início

- **Pull requests:** vêm do GitHub pelo [gh](https://cli.github.com), que precisa estar instalado e com login (`gh auth login`). O app nunca vê o seu token. A consulta roda ao abrir e a cada 15 minutos, e o app notifica quando surge uma revisão para você ou quando um PR seu completa 3 dias parado.
- **Diário:** lê, com o git da máquina, os seus commits em todos os repositórios que encontrar nos discos locais (no Linux e no macOS, na sua pasta de usuário). Os seus são os que têm o `user.email` do git, mais os feitos pelo site do GitHub com o seu `user.name`. "Copiar resumo" gera um Markdown por repositório e tipo de commit.

## MockServer

Responde às rotas que você cadastrar e guarda na memória as últimas 200 requisições, para inspecionar e reenviar. Qualquer rota sem regra responde 404, mas também aparece no log.

- **Docker:** o container acessa `http://host.docker.internal:4010`. No Linux, suba o container com `--add-host=host.docker.internal:host-gateway` e ligue "Aceitar conexões de outras máquinas" em Configurar.
- **Webhooks da internet:** "Criar URL pública" usa o [cloudflared](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/), que precisa estar instalado. Enquanto ela existir, qualquer pessoa com o endereço alcança o MockServer e o tráfego passa pela Cloudflare. Se você já usa outro túnel, como o ngrok, cole a URL em Configurar.
- **Regras:** ficam em `mock-server.json`, na pasta de configuração do app, em texto puro. Não coloque tokens reais nelas.

## Desenvolver

Precisa de Node 22.18+, Rust e os [pré-requisitos do Tauri](https://v2.tauri.app/start/prerequisites/).

| Comando | O que faz |
|---|---|
| `npm install` | Instala as dependências |
| `npm run app` | Abre o app em modo de desenvolvimento |
| `npm test` e `cargo test` | Rodam os testes |
| `npm run app:build` | Gera o instalador em `target/release/bundle` |

## Criar uma ferramenta

1. Escreva a lógica com testes em `crates/core/src`. O servidor e a rede do MockServer ficam em `crates/mock`.
2. Exponha um comando em `src-tauri/src/commands.rs` e registre em `main.rs`.
3. Crie a tela em `src/tools` e inclua em `src/tools/index.ts`. O menu e a busca leem essa lista.

## Licença

MIT

Os ícones são, na maioria, do [Lucide](https://lucide.dev) (licença ISC, © Lucide Contributors).
