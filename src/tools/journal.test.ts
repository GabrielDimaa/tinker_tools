import assert from "node:assert/strict";
import { test } from "node:test";
import { range, summarize, when } from "./journal.ts";

const at = (...args: [number, number, number, number?, number?]) => new Date(...args).getTime() / 1000;

test("períodos seguem o calendário local", () => {
  const friday = new Date(2026, 11, 11, 15, 30);
  assert.deepEqual(range("today", friday), { since: at(2026, 11, 11), until: at(2026, 11, 12) });
  assert.deepEqual(range("yesterday", friday), { since: at(2026, 11, 10), until: at(2026, 11, 11) });
  assert.deepEqual(range("week", friday), { since: at(2026, 11, 7), until: at(2026, 11, 12) });
  assert.deepEqual(range("year", friday), { since: at(2026, 0, 1), until: at(2026, 11, 12) });
  assert.equal(range("week", new Date(2026, 11, 13)).since, at(2026, 11, 7), "domingo fecha a semana");
  assert.equal(range("week", new Date(2026, 11, 14)).since, at(2026, 11, 14), "segunda abre outra");
  assert.equal(range("yesterday", new Date(2027, 0, 1)).since, at(2026, 11, 31));
});

const repo = (...subjects: string[]) => ({
  name: "api",
  path: "/api",
  commits: subjects.map((subject, i) => ({ hash: String(i), subject, time: at(2026, 11, 10, 9, i), github: null })),
});

test("o resumo agrupa por tipo e não perde commits fora do padrão", () => {
  const commits = repo("fix(auth)!: expira sessão", "Ajusta: algo", "feat: exporta CSV", "WIP", "toString: corrige");
  assert.equal(
    summarize([commits], "yesterday", new Date(2026, 11, 11)),
    `# Diário de 10/12/2026

## api

**Novidades**
- exporta CSV

**Correções**
- auth: expira sessão

**Outros**
- Ajusta: algo
- WIP
- toString: corrige
`,
  );
});

test("em mais de um dia, título e itens levam a data", () => {
  const text = summarize([repo("docs: guia")], "week", new Date(2026, 11, 11));
  assert.match(text, /^# Diário de 07\/12 a 11\/12\/2026\n/);
  assert.match(text, /- guia \(10\/12\)/);
});

test("a hora ganha o dia quando o período é maior", () => {
  const time = at(2026, 11, 10, 9, 5);
  assert.deepEqual(
    (["today", "week", "year"] as const).map((p) => when(time, p)),
    ["09:05", "qui 09:05", "10/12"],
  );
});
