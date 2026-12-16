# Tinker Tools

Canivete suíço local para desenvolvedores. O que você cola fica na sua máquina.

> **Este app foi 100% vibe codado com o [Claude](https://claude.com/claude-code).** O código, os testes, o logo e a documentação foram feitos pelo Claude. Leve isso em conta antes de usar ou contribuir.

**Hoje:** Início com seus pull requests e commits, UUID, senhas e chaves, QR Code (texto, link ou Wi-Fi), dados brasileiros (CPF, CNPJ alfanumérico, inscrição estadual, CNH, NF-e, telefone, e-mail e outros), hash e HMAC, Base64, Unix timestamp, cron, JWT, JSON, XML, SQL, comparador de payloads e MockServer, com busca rápida por `Ctrl+K`.

## Início

- **Pull requests:** vêm do GitHub pelo [gh](https://cli.github.com), que precisa estar instalado e com login (`gh auth login`). O resto do app funciona sem ele. Os seus aparecem com o status da revisão (mudanças pedidas, aprovado ou sem revisão), e os que tiveram merge hoje ficam no fim, em roxo. O app nunca vê o seu token. A consulta roda ao abrir e a cada 15 minutos, e o app notifica quando surge uma revisão para você ou quando um PR seu sem revisão completa 3 dias parado.
- **Diário:** lê, com o git da máquina, os seus commits em todos os repositórios que encontrar nos discos locais (no Linux e no macOS, na sua pasta de usuário). Os seus são os que têm o `user.email` do git, mais os feitos pelo site do GitHub com o seu `user.name`. "Copiar resumo" gera um Markdown por repositório e tipo de commit. Em "Pull requests", mostra os PRs que você abriu e os que revisou no período, pelo `gh`.

## MockServer

Responde às rotas que você cadastrar e guarda na memória as últimas 200 requisições, para inspecionar e reenviar. Qualquer rota sem regra responde 404, mas também aparece no log.

- **Docker:** o container acessa `http://host.docker.internal:4010`. No Linux, suba o container com `--add-host=host.docker.internal:host-gateway` e ligue "Aceitar conexões de outras máquinas" em Configurar.
- **Webhooks da internet:** "Criar URL pública" usa o [cloudflared](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/), que precisa estar instalado. Enquanto ela existir, qualquer pessoa com o endereço alcança o MockServer e o tráfego passa pela Cloudflare. Se você já usa outro túnel, como o ngrok, cole a URL em Configurar.
- **Notificação:** com a janela escondida ou minimizada, cada requisição gera um aviso do sistema só com o método, porque o Windows guarda as notificações e o caminho pode ter segredo. Em uma rajada, sai no máximo um aviso a cada 10 segundos. Clicar no aviso abre o MockServer, e ele pode ser desligado em Configurar. Por padrão, fechar a janela deixa o app na bandeja e o MockServer respondendo; para encerrar de vez, use Sair no ícone ou desmarque "Manter na bandeja ao fechar" em Configurações.
- **Regras:** ficam em `mock-server.json`, na pasta de configuração do app, em texto puro. Não coloque tokens reais nelas.

## Atualizações

Ao abrir e a cada 2 horas, o app consulta a última release no GitHub. Se houver versão nova, uma faixa no topo oferece a atualização: ele baixa, confere a assinatura, instala e reabre. Nada do que você cola é enviado.

## Rodar em desenvolvimento

1. Instale o [Node](https://nodejs.org) 22.18 ou mais novo, o [Rust](https://rustup.rs) e os [pré-requisitos do Tauri](https://v2.tauri.app/start/prerequisites/) para o seu sistema.
2. Baixe o projeto e instale as dependências:
   ```sh
   git clone https://github.com/GabrielDimaa/tinker_tools.git
   cd tinker_tools
   npm install
   ```
3. Abra o app:
   ```sh
   npm run app
   ```

A primeira vez demora alguns minutos, porque o Rust compila todas as dependências. Depois disso, mudanças em `src` aparecem na hora, e mudanças em Rust recompilam e reabrem o app. Ele usa o mesmo arquivo de regras do MockServer que o app instalado.

O `git`, o `gh` e o `cloudflared` só são necessários para o Diário, os pull requests e a URL pública do MockServer.

| Comando | O que faz |
|---|---|
| `npm test` | Roda os testes da interface |
| `npm run build` e depois `cargo test --workspace` | Rodam os testes em Rust, que precisam da interface gerada |
| `npm run app:build` | Gera o instalador em `target/release/bundle` |

## Publicar uma versão

1. Mude `version` em `src-tauri/Cargo.toml`, rode `cargo check` para atualizar o `Cargo.lock` e escreva as novidades no [CHANGELOG.md](CHANGELOG.md). Faça o commit e envie.
2. No GitHub, abra Releases > Draft a new release, crie a tag com o mesmo número (`v0.1.0`), escreva as notas e publique.
3. O GitHub gera o instalador do Windows e o anexa à release. Linux e macOS não têm instalador: quem usa precisa gerar com `npm run app:build`. Acompanhe em Actions. O último arquivo enviado é o `latest.json`, que faz os apps instalados oferecerem a atualização.

Antes da primeira versão com atualização automática, crie a chave que assina os instaladores:

1. Rode `npx tauri signer generate -w ../tinker-tools.key`, que grava a chave fora do projeto, e escolha uma senha.
2. Copie o conteúdo de `tinker-tools.key.pub` para `plugins.updater.pubkey`, em `src-tauri/tauri.conf.json`.
3. No GitHub, em Settings > Secrets and variables > Actions, crie `TAURI_SIGNING_PRIVATE_KEY`, com o conteúdo de `tinker-tools.key`, e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, com a senha.

**Guarde uma cópia da chave e da senha.** Sem elas, os apps já instalados não aceitam mais atualizações.

O instalador não tem assinatura paga, então o Windows avisa que o autor é desconhecido.

## Criar uma ferramenta

1. Escreva a lógica com testes em `crates/core/src`. O servidor e a rede do MockServer ficam em `crates/mock`.
2. Exponha um comando em `src-tauri/src/commands.rs` e registre em `main.rs`.
3. Crie a tela em `src/tools` e inclua em `src/tools/index.ts`. O menu e a busca leem essa lista.

## Licença

MIT

Os ícones são, na maioria, do [Lucide](https://lucide.dev) (licença ISC, © Lucide Contributors).
