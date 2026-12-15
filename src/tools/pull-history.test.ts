import assert from "node:assert/strict";
import { test } from "node:test";
import { type HistoryPull, type Page, entries, loadAll, summarizePulls } from "./pull-history.ts";

const since = Date.parse("2026-12-14T03:00:00Z") / 1000;
const until = Date.parse("2026-12-15T03:00:00Z") / 1000;

const pull = (title: string, extra: Partial<HistoryPull> = {}): HistoryPull => ({
  title,
  url: title,
  number: 7,
  createdAt: "2026-12-14T12:00:00Z",
  updatedAt: "2026-12-14T12:00:00Z",
  mergedAt: null,
  reviewDecision: null,
  viewerLatestReview: null,
  additions: 1,
  deletions: 0,
  repository: { name: "api" },
  state: "OPEN",
  reviews: { nodes: [] },
  ...extra,
});
const review = (state: string, submittedAt: string, viewerDidAuthor = true) => ({ viewerDidAuthor, state, submittedAt });
const list = (items: HistoryPull[], total = items.length) => ({ total, items });

test("status dos que abri, só os criados no período", () => {
  const opened = [
    pull("aberto"),
    pull("aprovado", { reviewDecision: "APPROVED" }),
    pull("mudanças", { reviewDecision: "CHANGES_REQUESTED" }),
    pull("merge", { state: "MERGED", reviewDecision: "APPROVED" }),
    pull("fechado", { state: "CLOSED" }),
    pull("antes", { createdAt: "2026-12-14T02:59:59Z" }),
  ];
  const result = entries({ opened: list(opened), reviewed: list([]) }, since, until);
  assert.deepEqual(
    result.opened.map((e) => [e.pull.title, e.status]),
    [
      ["aberto", "open"],
      ["aprovado", "approved"],
      ["mudanças", "changes"],
      ["merge", "merged"],
      ["fechado", "closed"],
    ],
  );
});

test("revisados: hora e resultado da minha última revisão no período", () => {
  const reviewed = [
    pull("aprovei depois", {
      reviews: {
        nodes: [
          review("CHANGES_REQUESTED", "2026-12-14T12:00:00Z"),
          review("APPROVED", "2026-12-14T19:00:00Z"),
          review("COMMENTED", "2026-12-14T20:00:00Z"),
          review("CHANGES_REQUESTED", "2026-12-14T21:00:00Z", false),
        ],
      },
    }),
    pull("só comentei", { reviews: { nodes: [review("COMMENTED", "2026-12-14T10:00:00Z")] } }),
    pull("merge", { state: "MERGED", reviews: { nodes: [review("CHANGES_REQUESTED", "2026-12-14T11:00:00Z")] } }),
    pull("revisei ontem", { reviews: { nodes: [review("APPROVED", "2026-12-13T12:00:00Z")] } }),
  ];
  const result = entries({ opened: list([], 150), reviewed: list(reviewed) }, since, until);
  assert.deepEqual(
    result.reviewed.map((e) => [e.pull.title, e.status, new Date(e.time * 1000).toISOString()]),
    [
      ["só comentei", "open", "2026-12-14T10:00:00.000Z"],
      ["merge", "merged", "2026-12-14T11:00:00.000Z"],
      ["aprovei depois", "approved", "2026-12-14T20:00:00.000Z"],
    ],
  );
});

test("resumo em Markdown", () => {
  const now = new Date(2026, 11, 11);
  const e = (title: string, status: "merged" | "approved") => ({ pull: pull(title), time: now.getTime() / 1000, status });
  assert.equal(
    summarizePulls([e("QR Code", "merged")], [e("Alíquotas", "approved")], "today", now),
    "# Pull requests de 11/12/2026\n\n## Abertos\n\n- QR Code (api #7): Merge feito\n\n## Revisados\n\n- Alíquotas (api #7): Aprovado\n",
  );
  assert.match(summarizePulls([], [e("x", "approved")], "week", now), /^# Pull requests de 07\/12 a 11\/12\/2026\n\n## Revisados\n\n- x \(api #7\): Aprovado \(11\/12\)\n$/);
});

test("carrega página por página e para quando pedem", async () => {
  const pages: Record<string, Page> = {
    start: { total: 3, items: [pull("a"), pull("b")], next: "c1" },
    c1: { total: 3, items: [pull("c")], next: null },
  };
  const seen: string[] = [];
  await loadAll(
    async (after) => pages[after ?? "start"],
    (p) => seen.push(`${p.items.map((i) => i.title).join("")} de ${p.total}${p.done ? " fim" : ""}`),
    () => false,
  );
  assert.deepEqual(seen, ["ab de 3", "abc de 3 fim"]);

  let stopped = false;
  const calls: (string | null)[] = [];
  await loadAll(
    async (after) => {
      calls.push(after);
      stopped = true;
      return pages[after ?? "start"];
    },
    () => assert.fail("não devia avisar depois de parar"),
    () => stopped,
  );
  assert.deepEqual(calls, [null]);
});
