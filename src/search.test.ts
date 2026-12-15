import assert from "node:assert/strict";
import { test } from "node:test";
import { score } from "./search.ts";

test("ignora acentos e maiúsculas", () => {
  assert.equal(score("configuracoes", "Configurações", []), 1);
});

test("exige todos os termos", () => {
  assert.ok(score("json min", "JSON Minificar", []) > 0);
  assert.equal(score("json xyz", "JSON Minificar", []), 0);
});

test("nome vem antes de palavra-chave, que vem antes de trecho no meio", () => {
  const exact = score("jwt", "JWT", []);
  const prefix = score("jwt", "JWT Decodificar", []);
  const keyword = score("jwt", "Base64", ["jwt"]);
  const middle = score("wt", "JWT", []);
  assert.ok(exact > prefix && prefix > keyword && keyword > middle && middle > 0);
});

test("a ação com a busca inteira vem antes da que só tem as palavras soltas", () => {
  const key = score("gerar chave", "Senhas e chaves Gerar chave", []);
  const password = score("gerar chave", "Senhas e chaves Gerar senha", []);
  assert.ok(key > password && password > 0);
});
