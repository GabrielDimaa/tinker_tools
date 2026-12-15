---
name: release
description: Prepara uma versão nova do Tinker Tools. Sugere o número, roda os checks, escreve o CHANGELOG, atualiza o Cargo.toml, gera o instalador e pede a revisão. Só use quando o dono do projeto pedir, por /release.
disable-model-invocation: true
---

# Preparar uma versão

Siga os passos em ordem. Pare e avise quando algo falhar, sem pular para o próximo. Responda em português do Brasil.

## 1. O que entra

- Última versão: `git describe --tags --abbrev=0`.
- Mudanças: `git log <tag>..HEAD --oneline` e `git status --short`. O que não tem commit também entra na versão; liste para o dono confirmar.
- Sugira o número: **minor** (1.4.0 → 1.5.0) se houver ferramenta ou função nova, **patch** (1.4.0 → 1.4.1) se só houver correções. Se ele passou o número em `$ARGUMENTS`, use esse.

## 2. Checks

Rode, nesta ordem, e pare no primeiro que falhar:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
npm test
npm run build
cargo test --workspace --locked
```

`npm run build` vem antes do `cargo test`, porque o `src-tauri` precisa de `dist/`.

## 3. CHANGELOG

Escreva a seção nova no topo do `CHANGELOG.md`, logo abaixo do parágrafo de introdução:

```markdown
## 1.5.0 (20/12/2026)
- Uma linha por novidade, do ponto de vista de quem usa o app
```

- A data é a de hoje, no formato dd/mm/aaaa.
- Escreva o que o usuário percebe, não detalhes de código. Junte commits do mesmo assunto em uma linha.
- Texto puro, sem negrito, links ou código: o app mostra os itens como texto.
- Mostre a seção e **espere a aprovação** antes de seguir.

## 4. Número da versão

- Mude `version` em `src-tauri/Cargo.toml`.
- Rode `cargo check` para atualizar o `Cargo.lock`.
- Confira com `git diff --stat` que só esses dois arquivos mudaram neste passo.

## 5. Instalador

- Rode `npm run app:build`. No Windows, ele falha se o app estiver aberto a partir de `target/release`; peça para fechar o app, não encerre o processo.
- Informe o tamanho do instalador em `target/release/bundle`. Compare com cerca de 2,4 MB e avise se cresceu muito.

## 6. Revisão

Chame o agente `revisor` com a lista de mudanças desde a última tag (commits e o que não tem commit). Mostre o que ele encontrar. Se houver algo importante, pergunte se corrige antes de seguir.

## 7. Entrega

Mostre um resumo: número, seção do CHANGELOG, resultado dos checks, tamanho do instalador e achados da revisão. Diga o que não foi testado.

Depois **espere o dono pedir** cada ação, sem fazer nenhuma por conta própria:

- **Commit:** a mensagem segue o padrão do histórico, só `v1.5.0`.
- **Push.**
- **Release no GitHub:** ele costuma criar pelo site. Se pedir pelo terminal, use `gh release create v1.5.0 --title v1.5.0 --notes "<itens da seção do CHANGELOG>"`, que cria a tag e dispara o `release.yml`.

## Nunca

- Ler, mostrar ou mexer na chave privada `../tinker-tools.key`.
- Trocar a `pubkey` em `src-tauri/tauri.conf.json`.
- Criar tag, fazer push ou publicar release sem o pedido do dono.
