import assert from "node:assert/strict";
import { test } from "node:test";
import { describeTime } from "./jwt-time.ts";

const now = 1_700_000_000_000;
const at = (offset: number) => describeTime(now / 1000 + offset, now);

test("descreve passado e futuro na maior unidade", () => {
  assert.match(at(-7_300), /\(há 2 horas\)$/);
  assert.match(at(90), /\(em 1 minuto\)$/);
  assert.match(at(86_400 * 3), /\(em 3 dias\)$/);
  assert.match(at(0), /\(agora\)$/);
});

test("não quebra com data fora do intervalo", () => {
  assert.match(describeTime(1e20, now), /fora do intervalo/);
});
