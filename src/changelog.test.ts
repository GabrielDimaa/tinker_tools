import assert from "node:assert/strict";
import { test } from "node:test";
import { news, parse } from "./changelog.ts";

const md = `# Novidades

Texto que não é versão.

## 1.10.0 (20/12/2026)
- Uma coisa
- Outra coisa

## 1.9.0
- Sem data

## 1.2.0 (14/12/2026)
- Antiga
`;

test("lê as versões e as novidades", () => {
  assert.deepEqual(parse(md.replaceAll("\n", "\r\n")), [
    { version: "1.10.0", date: "20/12/2026", items: ["Uma coisa", "Outra coisa"] },
    { version: "1.9.0", date: "", items: ["Sem data"] },
    { version: "1.2.0", date: "14/12/2026", items: ["Antiga"] },
  ]);
});

test("mostra só o que veio depois da versão aberta antes", () => {
  const releases = parse(md);
  const versions = (seen: string, current: string) => news(releases, seen, current).map((r) => r.version);
  assert.deepEqual(versions("1.9.0", "1.10.0"), ["1.10.0"]);
  assert.deepEqual(versions("1.2.0", "1.10.0"), ["1.10.0", "1.9.0"]);
  assert.deepEqual(versions("1.2.0", "1.9.0"), ["1.9.0"]);
  assert.deepEqual(versions("1.10.0", "1.10.0"), []);
  assert.deepEqual(versions("1.10.0", "1.10.1"), []);
});
