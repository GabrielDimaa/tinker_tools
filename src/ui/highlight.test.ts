import assert from "node:assert/strict";
import { test } from "node:test";
import { type Language, LIMIT, highlight } from "./highlight.ts";

const colored = (text: string, language: Language) => {
  const parts = highlight(text, language);
  assert.equal(parts.map((p) => p.text).join(""), text);
  return parts.filter((p) => p.kind).map((p) => `${p.kind} ${p.text}`);
};

test("JSON: separa propriedade, texto, número e literal", () => {
  assert.deepEqual(colored('{\n  "a\\"b": "x: true 1",\n  "n": -1.5e+3, "l": [true, null, "é"]\n}', "json"), [
    'key "a\\"b"',
    'string "x: true 1"',
    'key "n"',
    "number -1.5e+3",
    'key "l"',
    "literal true",
    "literal null",
    'string "é"',
  ]);
});

const keywords = (text: string) => colored(text, "sql").map((p) => p.replace("keyword ", ""));

test("SQL: só palavras reservadas", () => {
  assert.deepEqual(keywords("select SUM(p.total) AS total FROM pedidos p WHERE p.order = 1 AND selecionado IS NULL"), [
    "select", "AS", "FROM", "WHERE", "AND", "IS", "NULL",
  ]);
  assert.deepEqual(keywords("a LEFT JOIN b, LEFT(nome, 2), REPLACE(x, 'a', 'b')"), ["LEFT", "JOIN"]);
  assert.deepEqual(keywords("@from #table não_in inÃ from_x"), []);
});

test("SQL: ignora textos, identificadores entre aspas e comentários", () => {
  assert.deepEqual(keywords(`'it''s from' "select" [order] \`group\` -- where\n/* join\nfrom */ $x$ select $x$ ON`), ["ON"]);
});

test("texto grande sai inteiro, sem cor", () => {
  const text = "1".repeat(LIMIT + 1);
  assert.deepEqual(highlight(text, "json"), [{ text }]);
});

test("XML: tag, atributo, valor e comentário", () => {
  assert.deepEqual(colored('<?xml version="1.0"?>\n<a:b x = "1 > 2" y=\'z\'>texto x="não"<!-- c --><c/><![CDATA[<d e="f">]]></a:b>', "xml"), [
    "key xml",
    "attribute version",
    'string "1.0"',
    "key a:b",
    "attribute x",
    'string "1 > 2"',
    "attribute y",
    "string 'z'",
    "comment <!-- c -->",
    "key c",
    "key a:b",
  ]);
});
