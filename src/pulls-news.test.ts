import assert from "node:assert/strict";
import { test } from "node:test";
import { type Pull, ago, describeNews, groupMine } from "./pulls-news.ts";

const now = new Date("2026-12-11T12:00:00Z");
const minus = (hours: number) => new Date(now.getTime() - hours * 3_600_000);
const pull = (title: string, idleHours = 0, reviewDecision: string | null = null): Pull => ({
  title,
  url: title,
  number: 1,
  createdAt: "2026-12-01T00:00:00Z",
  updatedAt: minus(idleHours).toISOString(),
  mergedAt: null,
  reviewDecision,
  additions: 1,
  deletions: 0,
  repository: { name: "api" },
});
const pulls = (review: Pull[], mine: Pull[] = []) => ({
  review: { total: review.length, items: review },
  mine: { total: mine.length, items: mine },
  merged: { total: 0, items: [] },
});

test("tempo parado", () => {
  assert.deepEqual(
    [0.5, 1, 23.9, 24, 72].map((h) => ago(minus(h).toISOString(), now)),
    ["há menos de 1 hora", "há 1 hora", "há 23 horas", "há 1 dia", "há 3 dias"],
  );
});

test("avisa só o que é novo desde a última verificação", () => {
  const last = minus(0.25);
  assert.equal(describeNews(pulls([pull("a")]), last, pulls([pull("a")]), now), "");
  assert.equal(describeNews(pulls([pull("a")]), last, pulls([pull("b")]), now), "Aguardando sua revisão: b");
  const mine = [pull("recente", 71), pull("completou", 72.1), pull("antigo", 90), pull("aprovado", 72.1, "APPROVED")];
  assert.equal(describeNews(pulls([]), last, pulls([], mine), now), "Sem revisão há 3 dias: completou");
});

test("agrupa os meus por status, com o que depende de mim primeiro", () => {
  const mine = [pull("a"), pull("b", 0, "APPROVED"), pull("c", 0, "REVIEW_REQUIRED"), pull("d", 0, "CHANGES_REQUESTED")];
  const { items, summary } = groupMine(mine);
  assert.deepEqual(items.map((p) => p.title), ["d", "b", "a", "c"]);
  assert.equal(summary, "1 com mudanças pedidas, 1 aprovado, 2 sem revisão");
  assert.equal(groupMine([pull("b", 0, "APPROVED"), pull("e", 0, "APPROVED")]).summary, "2 aprovados");
  assert.equal(groupMine([]).summary, "");
});

test("resume quando há muitos", () => {
  const many = ["a", "b", "c", "d"].map((t) => pull(t));
  assert.match(describeNews(pulls([]), now, pulls(many), now), /^.*a\n.*b\ne mais 2$/);
});
