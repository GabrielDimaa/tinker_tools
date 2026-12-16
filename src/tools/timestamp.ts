import { relativeTime } from "./jwt-time.ts";

export type Unit = "s" | "ms";

const LOCAL = new Intl.DateTimeFormat("pt-BR", {
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
  hour: "2-digit",
  minute: "2-digit",
  second: "2-digit",
  timeZoneName: "shortOffset",
});
// Só ISO 8601: o Date.parse aceita outros formatos, mas cada motor lê de um jeito.
const ISO = /^(\d{4}-\d{2}-\d{2})(?:[T ](\d{2}:\d{2}(?::\d{2}(?:\.\d{1,3})?)?))?(Z|[+-]\d{2}:?\d{2})?$/i;

/** Converte um timestamp (inteiro) ou uma data ISO em milissegundos desde 1970. */
export function parseTimestamp(input: string, unit: Unit): number {
  const text = input.trim();
  let ms: number;
  if (/^-?\d+$/.test(text)) {
    ms = Number(text) * (unit === "s" ? 1000 : 1);
  } else {
    const match = ISO.exec(text);
    if (!match) throw new Error("Use um número inteiro ou uma data ISO, como 2025-12-16T13:00:00-03:00.");
    const [, day, time = "00:00", zone = ""] = match;
    // Sem fuso, vale o horário local, inclusive quando só há a data.
    ms = Date.parse(`${day}T${time}${zone.replace(/^([+-]\d{2})(\d{2})$/, "$1:$2").toUpperCase()}`);
  }
  if (Number.isNaN(new Date(ms).getTime())) throw new Error("Data fora do intervalo aceito.");
  return ms;
}

/** As formas de mostrar o instante, na ordem da tela. */
export function timestampRows(ms: number, now: number): [string, string][] {
  const date = new Date(ms);
  return [
    ["Segundos", String(Math.floor(ms / 1000))],
    ["Milissegundos", String(ms)],
    ["ISO 8601 (UTC)", date.toISOString()],
    ["Data local", LOCAL.format(date)],
    ["Relativo", relativeTime(ms / 1000, now)],
  ];
}
