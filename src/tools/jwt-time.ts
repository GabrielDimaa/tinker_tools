const DATE = new Intl.DateTimeFormat("pt-BR", { dateStyle: "short", timeStyle: "medium" });
const RELATIVE = new Intl.RelativeTimeFormat("pt-BR", { numeric: "auto" });
const UNITS = [
  ["year", 31_536_000],
  ["month", 2_592_000],
  ["day", 86_400],
  ["hour", 3_600],
  ["minute", 60],
  ["second", 1],
] as const;

/** Descreve uma data do token (segundos Unix) em horário local e relativo a `now` (ms). */
export function describeTime(seconds: number, now: number): string {
  const date = new Date(seconds * 1000);
  if (Number.isNaN(date.getTime())) return `${seconds} (fora do intervalo de datas)`;
  return `${DATE.format(date)} (${relativeTime(seconds, now)})`;
}

/** "há 2 horas", "em 3 dias" ou "agora", na maior unidade que cabe. */
export function relativeTime(seconds: number, now: number): string {
  const diff = Math.trunc(seconds - now / 1000);
  const [unit, size] = UNITS.find(([, s]) => Math.abs(diff) >= s) ?? UNITS[UNITS.length - 1];
  return RELATIVE.format(Math.trunc(diff / size), unit);
}
