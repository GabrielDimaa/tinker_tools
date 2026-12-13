export type Pull = {
  title: string;
  url: string;
  number: number;
  createdAt: string;
  updatedAt: string;
  repository: { name: string };
};
export type PullList = { total: number; items: Pull[] };
export type Pulls = { review: PullList; mine: PullList };

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;
const STALE = 3 * DAY;

const plural = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

export function ago(iso: string, now: Date) {
  const ms = now.getTime() - Date.parse(iso);
  if (ms < HOUR) return "há menos de 1 hora";
  return `há ${ms < DAY ? plural(Math.floor(ms / HOUR), "hora", "horas") : plural(Math.floor(ms / DAY), "dia", "dias")}`;
}

/** Texto da notificação: revisões novas e PRs meus que acabaram de completar 3 dias parados. */
export function describeNews(before: Pulls, checkedAt: Date, after: Pulls, now: Date) {
  const known = new Set(before.review.items.map((p) => p.url));
  const idle = (p: Pull, at: Date) => at.getTime() - Date.parse(p.updatedAt) >= STALE;
  const review = after.review.items.filter((p) => !known.has(p.url));
  const stale = after.mine.items.filter((p) => idle(p, now) && !idle(p, checkedAt));

  const lines = [
    ...review.map((p) => `Aguardando sua revisão: ${p.title}`),
    ...stale.map((p) => `Sem revisão há 3 dias: ${p.title}`),
  ];
  // O Windows corta notificações longas.
  return lines.length > 3 ? [...lines.slice(0, 2), `e mais ${lines.length - 2}`].join("\n") : lines.join("\n");
}
