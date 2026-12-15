import type { Pull, PullList } from "../pulls-news.ts";
import { type Period, manyDays, periodLabel, shortDate } from "./journal.ts";

type Review = { viewerDidAuthor: boolean; state: string; submittedAt: string | null };
export type HistoryPull = Pull & { state: "OPEN" | "CLOSED" | "MERGED"; reviews: { nodes: Review[] } };
type HistoryList = Omit<PullList, "items"> & { items: HistoryPull[] };
export type History = { opened: HistoryList; reviewed: HistoryList };
export type Page = HistoryList & { next: string | null };
export type Progress = HistoryList & { done: boolean };

/** Busca página por página até o fim e avisa a cada uma. Para entre as páginas quando `stopped` vira verdadeiro. */
export async function loadAll(
  fetch: (after: string | null) => Promise<Page>,
  onPage: (progress: Progress) => void,
  stopped: () => boolean,
) {
  let after: string | null = null;
  let items: HistoryPull[] = [];
  do {
    const page: Page = await fetch(after);
    if (stopped()) return;
    items = [...items, ...page.items];
    after = page.next;
    onPage({ total: page.total, items, done: !after });
  } while (after);
}

export type PullStatus = "open" | "approved" | "changes" | "merged" | "closed";
export type Entry = { pull: HistoryPull; time: number; status: PullStatus };

export const STATUS_TEXT: Record<PullStatus, string> = {
  open: "Aberto",
  approved: "Aprovado",
  changes: "Mudanças pedidas",
  merged: "Merge feito",
  closed: "Fechado sem merge",
};

const seconds = (iso: string) => Date.parse(iso) / 1000;

const finished = (p: HistoryPull): PullStatus | undefined =>
  p.state === "MERGED" ? "merged" : p.state === "CLOSED" ? "closed" : undefined;

const decision = (state?: string | null): PullStatus =>
  state === "CHANGES_REQUESTED" ? "changes" : state === "APPROVED" ? "approved" : "open";

/**
 * Os PRs abertos no período, pela data de criação, e os revisados, pela data da última revisão sua no período.
 * O status dos revisados é o resultado da sua última aprovação ou pedido de mudanças, se o PR ainda estiver aberto.
 */
export function entries(history: History, since: number, until: number) {
  const inside = (time: number) => time >= since && time < until;
  const opened = history.opened.items
    .map((pull) => ({ pull, time: seconds(pull.createdAt), status: finished(pull) ?? decision(pull.reviewDecision) }))
    .filter((e) => inside(e.time))
    .sort((a, b) => a.time - b.time);
  const reviewed = history.reviewed.items
    .flatMap((pull): Entry[] => {
      const mine = pull.reviews.nodes.filter((r) => r.viewerDidAuthor && r.submittedAt && inside(seconds(r.submittedAt)));
      const last = mine.at(-1)?.submittedAt;
      if (!last) return [];
      const verdict = mine.findLast((r) => r.state === "APPROVED" || r.state === "CHANGES_REQUESTED");
      return [{ pull, time: seconds(last), status: finished(pull) ?? decision(verdict?.state) }];
    })
    .sort((a, b) => a.time - b.time);
  return { opened, reviewed };
}

/** Resumo em Markdown. Em mais de um dia, cada item leva a data. */
export function summarizePulls(opened: Entry[], reviewed: Entry[], period: Period, now: Date) {
  const line = ({ pull, time, status }: Entry) =>
    `- ${pull.title} (${pull.repository.name} #${pull.number}): ${STATUS_TEXT[status]}${manyDays(period) ? ` (${shortDate(time)})` : ""}`;
  const sections = [
    ["Abertos", opened],
    ["Revisados", reviewed],
  ].flatMap(([title, list]) => (list.length ? [`## ${title}\n\n${(list as Entry[]).map(line).join("\n")}`] : []));
  return [`# Pull requests ${periodLabel(period, now)}`, ...sections].join("\n\n") + "\n";
}
