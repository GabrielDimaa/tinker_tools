import assert from "node:assert/strict";
import { test } from "node:test";
import { describeCron, nextRuns, parseCron } from "./cron.ts";

const sentence = (expr: string) => describeCron(parseCron(expr));
const runs = (expr: string, after: Date, count = 5) =>
  nextRuns(parseCron(expr), after, count).map((d) => `${d.getFullYear()}-${d.getMonth() + 1}-${d.getDate()} ${d.getHours()}:${d.getMinutes()}`);

test("descreve os exemplos comuns", () => {
  assert.equal(sentence("*/5 * * * *"), "A cada 5 minutos");
  assert.equal(sentence("0 * * * *"), "No minuto 0 de cada hora");
  assert.equal(sentence("0 0 * * *"), "Às 00:00, todo dia");
  assert.equal(sentence("0 9 * * 1-5"), "Às 09:00, de segunda a sexta");
  assert.equal(sentence("0 0 1 1 *"), "Às 00:00, no dia 1, em janeiro");
  assert.equal(sentence("0 0 13 * 5"), "Às 00:00, no dia 13 ou sexta");
  assert.equal(sentence("0 0 */2 * 1"), "Às 00:00, a cada 2 dias e segunda");
  assert.equal(sentence("* * * * *"), "A cada minuto");
  assert.equal(sentence("0,30 9,18 * * *"), "Às 09:00, 09:30, 18:00 e 18:30, todo dia");
});

test("explica cada campo", () => {
  const meanings = parseCron("5/15 9-17 1,15 */3 0,6").map((f) => f.meaning);
  assert.deepEqual(meanings, [
    "a cada 15 minutos, do minuto 5 ao 59",
    "das 9h às 17h",
    "nos dias 1 e 15",
    "a cada 3 meses",
    "domingo e sábado",
  ]);
  assert.equal(parseCron("* * * * 7")[4].meaning, "domingo");
  assert.equal(parseCron("5-5 * * * *")[0].meaning, "no minuto 5");
});

test("recusa expressão inválida com o motivo", () => {
  assert.throws(() => parseCron("* * * *"), /5 campos/);
  assert.throws(() => parseCron("60 * * * *"), /Minuto: 60 está fora/);
  assert.throws(() => parseCron("* 17-9 * * *"), /Hora: o intervalo 17-9 está invertido/);
  assert.throws(() => parseCron("*/0 * * * *"), /passo/);
  assert.throws(() => parseCron("* * * * MON"), /Dia da semana: "MON" não é válido/);
  assert.throws(() => parseCron("@daily"), /5 campos/);
});

test("calcula as próximas execuções no horário local", () => {
  // Quarta, 16/12/2026 às 10:30.
  const now = new Date(2026, 11, 16, 10, 30, 15);
  assert.deepEqual(runs("0 9 * * 1-5", now), ["2026-12-17 9:0", "2026-12-18 9:0", "2026-12-21 9:0", "2026-12-22 9:0", "2026-12-23 9:0"]);
  assert.deepEqual(runs("*/20 * * * *", now, 3), ["2026-12-16 10:40", "2026-12-16 11:0", "2026-12-16 11:20"]);
  assert.deepEqual(runs("0 0 1 1 *", now, 2), ["2027-1-1 0:0", "2028-1-1 0:0"]);
  // Dia 13 ou sexta: as duas regras valem.
  assert.deepEqual(runs("0 0 13 * 5", now, 3), ["2026-12-18 0:0", "2026-12-25 0:0", "2027-1-1 0:0"]);
  // Com `*/2`, o dia do mês e o da semana precisam bater juntos.
  assert.deepEqual(runs("0 0 */2 * 1", now, 2), ["2026-12-21 0:0", "2027-1-11 0:0"]);
  assert.deepEqual(runs("0 0 29 2 *", now, 1), ["2028-2-29 0:0"]);
  assert.deepEqual(runs("0 0 30 2 *", now), []);
});
