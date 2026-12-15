# Tinker Tools

App desktop local com ferramentas para desenvolvedores (Tauri 2, Rust, React 19, TypeScript). O código roda em Windows, Linux e macOS, mas só o Windows tem instalador na release. Código aberto, licença MIT.

O [README](README.md) explica cada função, como criar uma ferramenta e como publicar uma versão. Aqui fica o que ele não diz. Leia-o também: @README.md

## Comandos

| Comando | O que faz |
|---|---|
| `npm run app` | Abre o app em desenvolvimento |
| `npm run build` | Confere os tipos e gera a interface em `dist/` |
| `npm test` | Testes da interface (`node --test`) |
| `node --test src/search.test.ts` | Um arquivo de teste da interface |
| `cargo test --workspace` | Testes em Rust |
| `cargo test -p tinker-core ie` | Só os testes cujo nome contém `ie` |
| `cargo fmt` e `cargo clippy --workspace --all-targets -- -D warnings` | Formatação e lint, sem avisos |
| `npm run app:build` | Gera o instalador em `target/release/bundle` |

- O `src-tauri` só compila se `dist/` existir. Em um clone novo, rode `npm run build` antes do `cargo test`.
- No Windows, o build falha se o app estiver aberto a partir de `target/release`, porque o `.exe` fica travado. Peça para fechar o app, não encerre o processo.

Antes de dar uma mudança como pronta, rode `cargo fmt`, o clippy, `cargo test --workspace`, `npm test` e `npm run build`. Nada disso roda no GitHub a cada push. O workflow `release.yml` só roda quando uma release é publicada no GitHub.

## Regras que não mudam sem o dono do projeto pedir

- **Ferramentas 100% locais:** nada do que o usuário cola sai da máquina. A CSP em `src-tauri/tauri.conf.json` bloqueia a rede na interface. As fontes vão embutidas. O app só acessa a internet para os PRs (pelo `gh`), para procurar atualizações nas releases do GitHub e para o que o usuário pedir no MockServer.
- **Nenhuma credencial guardada:** o `gh` cuida do login no GitHub e o app nunca vê o token. Se um dia o app precisar guardar um segredo, ele vai no cofre do sistema operacional, nunca em texto puro.
- **O log do MockServer fica só na memória**, porque as requisições podem trazer tokens.
- **Instalador leve** (cerca de 2,4 MB no Windows). Pense duas vezes antes de incluir uma dependência.
- **Sem banco de dados:** a configuração do MockServer é um JSON na pasta do app, e o tema fica no `localStorage`.
- **Bandeja:** fechar a janela deixa o app na bandeja, com o MockServer respondendo, enquanto "Manter na bandeja ao fechar" estiver ligado em Configurações. A opção vem ligada e fica no `localStorage`; desligada, fechar encerra tudo, sem processo em segundo plano.

Já decidido e fora do escopo: ferramenta de HTTP status, PRs do Azure DevOps ou GitLab, resumo do Diário com IA, atalho global e CI a cada push.

## Arquitetura

```
src/            interface em React
  tools/        uma tela por ferramenta; index.ts é a lista que alimenta o menu e a busca
  ui/           componentes compartilhados
src-tauri/      janela, comandos finos, git, gh e navegador
crates/core/    lógica pura: sem Tauri, disco ou rede
crates/mock/    servidor HTTP do MockServer (hyper e tokio)
```

O caminho de uma ferramenta é: tela em `src/tools` → `useCommand` → `src-tauri/src/commands.rs` → `crates/core`.

- **`src/useCommand.ts`** chama um comando do Rust sempre que os argumentos mudam e descarta respostas atrasadas. Ele devolve também os `args` que geraram o resultado. Compare-os quando mostrar dados antigos com um rótulo novo for um erro, como em `home.tsx`.
- **`commands.rs`** não tem lógica. Use `#[tauri::command(async)]`, para não travar a janela, e registre o comando em `main.rs`.
- **Erros** são `Result<_, String>`, com uma mensagem pronta para a tela que diz o que fazer.
- **`src/tools/types.ts`** descreve uma ferramenta. `actions` cria atalhos na busca, e `submenu` transforma essas ações em itens do menu (só Dados brasileiros usa).
- **`src/pulls.ts`** fica fora do React, porque a checagem de PRs a cada 15 minutos continua com outra tela aberta.
- **`src-tauri/src/process.rs`** é por onde passam o `git` e o `gh`, sem abrir uma janela de console no Windows. `browse` abre links no navegador e só deve receber endereços `https://` já conferidos.

### Pontos delicados

- **Atualização (`update.rs`, `UpdateBanner.tsx`):** usa o `tauri-plugin-updater` com o TLS do sistema no Windows e no macOS, para o instalador não crescer. O `latest.json` é montado por `.github/latest.mjs` só depois de todos os instaladores. Em desenvolvimento a checagem fica desligada. Nunca troque a `pubkey` depois da primeira versão publicada com ela: os apps instalados recusariam as próximas. A chave privada é do dono do projeto e não entra no repositório.
- **Diário (`journal.rs`):** procura repositórios sozinho, sem configuração. Faz poucas chamadas ao `git` de propósito, porque abrir processos no Windows é lento. Um commit só ganha link se já foi enviado ao GitHub.
- **MockServer:** se o arquivo de configuração existir mas não puder ser lido, o app não salva por cima dele. Por padrão, o servidor só aceita conexões da própria máquina.
- **Bandeja (`tray.rs`):** a opção fica no `localStorage`, e a interface a repassa ao Rust ao abrir. O aviso de requisição leva só o método, nunca o caminho, a query, os headers ou o corpo: o Windows guarda as notificações em disco. O `tauri-plugin-single-instance` traz de volta a janela escondida quando o app é aberto de novo. Ele só entra em release, porque em desenvolvimento o identificador é o mesmo do app instalado.
- **Documentos brasileiros (`crates/core/src/br`):** um documento novo entra no enum `Doc` e em `generate_one`, `inspect` e `mask`. Inclua-o também na lista `ALL` dos testes. O CNPJ pode ter letras.
- **CSS:** as cores são variáveis com `light-dark()` no início de `styles.css`. Use-as em vez de cores soltas, e confira a tela nos dois temas e em 900x600, o tamanho mínimo da janela.
- **Ícones:** um `path` de 24x24 em `src/ui/Icon.tsx`, de preferência do Lucide.
- **Logo:** edite `src-tauri/icon.svg` e gere os demais com `npx tauri icon src-tauri/icon.svg`. O comando cria também pastas e arquivos para Android, iOS e Windows Store, que não são usados. Mantenha só os que já estão no git.

## Convenções

- Interface, comentários, mensagens de erro e documentação em português do Brasil. Nomes no código em inglês, salvo termos brasileiros (`cpf`, `uf`, `placa`).
- Textos da interface curtos e diretos.
- Comentários só para o motivo que o código não mostra.
- Um atalho com limite conhecido leva `shortcut: <limite>; <quando melhorar>`. Busque por `shortcut:` para ver os atuais.
- Prefira a menor mudança que resolve o pedido por completo, sem funções ou opções que ninguém pediu.
- Lógica nova leva teste. Na interface, separe a lógica em um `.ts` sem React para testar com `node --test`, como `journal.ts` e `mock-rules.ts`. Os imports locais levam a extensão (`./x.ts`).

## Como trabalhar com o dono do projeto

- Responda em português do Brasil.
- Em mudanças visuais maiores, mostre a proposta antes e espere a autorização para desenvolver.
- Só faça commit, push ou tag quando ele pedir.
- Diga com clareza o que não foi testado.

## Skills e agente do projeto

Ficam em `.claude/`: a skill `release` (`/release`, prepara uma versão: checks, CHANGELOG, número e instalador) e o agente `revisor` (revisa uma mudança contra estas regras, só lendo). No dia a dia, confira no app só a tela que mudou.

## Testar no app de verdade (Windows)

O WebView2 aceita controle pelo protocolo do Chrome DevTools, o que permite clicar, digitar e tirar screenshots por um script Node:

1. Gere um executável com outro identificador, para não mexer na configuração real: `npx tauri build --no-bundle --config conf.json`, com `{"identifier":"io.github.gabrieldimaa.tinker-tools-teste"}` no arquivo. Copie o `.exe` para outra pasta.
2. Abra-o com `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333` e `WEBVIEW2_USER_DATA_FOLDER` em uma pasta temporária.
3. Conecte pelo `webSocketDebuggerUrl` que aparece em `http://127.0.0.1:9333/json`.
4. Para simular o GitHub, ponha um `gh` falso antes do real no `PATH`.

No fim, apague as pastas `io.github.gabrieldimaa.tinker-tools-teste` de `%APPDATA%` e `%LOCALAPPDATA%` e gere o build normal de novo: o passo 1 sobrescreve `target/release/tinker-tools.exe`.

## Pendências (dezembro de 2026)

Remova cada item quando for resolvido.

**Nunca testado**
- O app em Linux e macOS. Desde que o `release.yml` passou a gerar só o Windows, nem o build roda mais neles.
- A atualização automática a partir de uma release real. No Windows, foi testada com um servidor local.
- O MockServer acessado por um container. O teste foi adiado pelo dono do projeto.
- O túnel com o `cloudflared` de verdade.
- A bandeja no Linux. Ela vem ligada, e no GNOME sem a extensão AppIndicator o ícone pode não aparecer: fechar a janela deixaria o app rodando sem ícone para voltar ou sair.

**Esperando decisão**
- Trocar o seletor "Ação" por abas ("Gerar | Validar e formatar") em Dados brasileiros, Base64, JSON e SQL. A proposta foi apresentada e ainda não foi aprovada.

**Ideias para depois, sem prioridade:** conversor de timestamp, URL encode/decode, testador de regex, explicador de cron, diff de texto, bcrypt, AES-GCM, JSON para TypeScript, caminho de um valor no JSON, bases numéricas, chmod, maiúsculas e minúsculas (camelCase, snake_case) e contraste de cores.

As telas no Figma estão mais antigas que o app. Em caso de diferença, vale o código.
