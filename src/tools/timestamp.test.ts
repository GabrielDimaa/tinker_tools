import assert from "node:assert/strict";
import { test } from "node:test";
import { parseTimestamp, timestampRows } from "./timestamp.ts";

test("lê o número na unidade escolhida", () => {
  assert.equal(parseTimestamp(" 1765900800 ", "s"), 1_765_900_800_000);
  assert.equal(parseTimestamp("1765900800123", "ms"), 1_765_900_800_123);
  assert.equal(parseTimestamp("-1", "s"), -1000);
});

test("lê data ISO com e sem fuso", () => {
  assert.equal(parseTimestamp("2025-12-16T16:00:00Z", "s"), 1_765_900_800_000);
  assert.equal(parseTimestamp("2025-12-16T13:00:00.5-03:00", "s"), 1_765_900_800_500);
  assert.equal(parseTimestamp("2025-12-16 13:00-0300", "ms"), 1_765_900_800_000);
  assert.equal(parseTimestamp("2025-12-16", "s"), new Date(2025, 11, 16).getTime());
});

test("recusa texto que não é timestamp nem ISO", () => {
  assert.throws(() => parseTimestamp("16/12/2025", "s"), /data ISO/);
  assert.throws(() => parseTimestamp("1765900800.5", "s"), /data ISO/);
  assert.throws(() => parseTimestamp("99999999999999999", "s"), /fora do intervalo/);
});

test("mostra o instante em todas as formas", () => {
  const rows = Object.fromEntries(timestampRows(1_765_900_800_123, 1_765_900_800_123 + 7_200_000));
  assert.equal(rows["Segundos"], "1765900800");
  assert.equal(rows["Milissegundos"], "1765900800123");
  assert.equal(rows["ISO 8601 (UTC)"], "2025-12-16T16:00:00.123Z");
  assert.match(rows["Data local"], /^\d{2}\/\d{2}\/\d{4},? \d{2}:\d{2}:\d{2} GMT/);
  assert.equal(rows["Relativo"], "há 2 horas");
  assert.equal(timestampRows(-1500, 0)[0][1], "-2");
});
