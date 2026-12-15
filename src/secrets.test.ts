import assert from "node:assert/strict";
import { test } from "node:test";
import { SETS, key, password, strength } from "./secrets.ts";

test("senha: tamanho, um de cada conjunto e sem parecidos", () => {
  for (let i = 0; i < 200; i++) {
    const text = password(8, ["upper", "digits", "symbols"], true);
    assert.equal(text.length, 8);
    assert.match(text, /[A-Z]/);
    assert.match(text, /\d/);
    assert.ok([...text].some((c) => SETS.symbols.includes(c)));
    assert.doesNotMatch(text, /[a-z0O1lI]/);
  }
  assert.throws(() => password(20, [], false), /pelo menos um/);
  assert.throws(() => password(2, ["upper", "lower", "digits"], false), /pelo menos 3 caracteres/);
  assert.notEqual(password(20, ["lower"], false), password(20, ["lower"], false));
});

test("força: tamanho vezes os bits de cada caractere", () => {
  assert.equal(strength(20, ["upper", "lower", "digits", "symbols"], false), 124);
  assert.equal(strength(10, ["digits"], false), 33);
});

test("chave: bits e formatos", () => {
  assert.match(key(256, "hex"), /^[0-9a-f]{64}$/);
  assert.match(key(128, "base64"), /^[A-Za-z0-9+/]{22}==$/);
  assert.match(key(512, "base64url"), /^[\w-]{86}$/);
});
