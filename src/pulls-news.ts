export type Pull = {
  title: string;
  url: string;
  number: number;
  createdAt: string;
  updatedAt: string;
  mergedAt: string | null;
  reviewDecision: string | null;
  viewerLatestReview: { state: string } | null;
  additions: number;
  deletions: number;
  repository: { name: string };
};
export type PullList = { total: number; items: Pull[] };
export type Pulls = { review: PullList; reviewed: PullList; mine: PullList; merged: PullList };
export type Status = "changes" | "approved" | "waiting";

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;
const STALE = 3 * DAY;

const plural = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

export function ago(iso: string, now: Date) {
  const ms = now.getTime() - Date.parse(iso);
  if (ms < HOUR) return "há menos de 1 hora";
  return `há ${ms < DAY ? plural(Math.floor(ms / HOUR), "hora", "horas") : plural(Math.floor(ms / DAY), "dia", "dias")}`;
}

export const status = (p: Pull): Status =>
  p.reviewDecision === "CHANGES_REQUESTED" ? "changes" : p.reviewDecision === "APPROVED" ? "approved" : "waiting";

/**
 * Pedidos de revisão e PRs que já revisei sem novo pedido, dos mais antigos para os mais novos.
 * Nos pedidos, uma revisão minha anterior não vale mais.
 */
export const toReview = ({ review, reviewed }: Pulls): PullList => ({
  total: review.total + reviewed.total,
  items: [...review.items.map((p) => ({ ...p, viewerLatestReview: null })), ...reviewed.items].sort(
    (a, b) => Date.parse(a.createdAt) - Date.parse(b.createdAt),
  ),
});

/** Meus PRs abertos: primeiro os que dependem de mim. Em cada status, mantém a ordem do GitHub. */
export function groupMine(items: Pull[]) {
  const by = (s: Status) => items.filter((p) => status(p) === s);
  const changes = by("changes");
  const approved = by("approved");
  const waiting = by("waiting");
  return {
    items: [...changes, ...approved, ...waiting],
    summary: [
      changes.length && `${changes.length} com mudanças pedidas`,
      approved.length && plural(approved.length, "aprovado", "aprovados"),
      waiting.length && `${waiting.length} sem revisão`,
    ]
      .filter(Boolean)
      .join(", "),
  };
}

/** Texto da notificação: revisões novas e PRs meus que acabaram de completar 3 dias parados. */
export function describeNews(before: Pulls, checkedAt: Date, after: Pulls, now: Date) {
  const known = new Set(before.review.items.map((p) => p.url));
  const idle = (p: Pull, at: Date) => at.getTime() - Date.parse(p.updatedAt) >= STALE;
  const review = after.review.items.filter((p) => !known.has(p.url));
  const stale = after.mine.items.filter((p) => status(p) === "waiting" && idle(p, now) && !idle(p, checkedAt));

  const lines = [
    ...review.map((p) => `Aguardando sua revisão: ${p.title}`),
    ...stale.map((p) => `Sem revisão há 3 dias: ${p.title}`),
  ];
  // O Windows corta notificações longas.
  return lines.length > 3 ? [...lines.slice(0, 2), `e mais ${lines.length - 2}`].join("\n") : lines.join("\n");
}
