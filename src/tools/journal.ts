export type Commit = { hash: string; time: number; subject: string; github: string | null };
export type Repo = { name: string; path: string; commits: Commit[] };
export type Journal = { scanned: number; repos: Repo[]; warnings: string[] };
export type Period = "today" | "yesterday" | "week" | "year";

/** Início (incluído) e fim (excluído) no fuso da máquina, em segundos desde 1970. A semana começa na segunda. */
export function range(period: Period, now: Date) {
  const day = (offset: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate() + offset);
  const [since, until] = {
    today: () => [day(0), day(1)],
    yesterday: () => [day(-1), day(0)],
    week: () => [day(-((now.getDay() + 6) % 7)), day(1)],
    year: () => [new Date(now.getFullYear(), 0, 1), day(1)],
  }[period]();
  return { since: since.getTime() / 1000, until: until.getTime() / 1000 };
}

const TYPES: [title: string, types: string[]][] = [
  ["Novidades", ["feat", "feature"]],
  ["Correções", ["fix", "hotfix", "bugfix"]],
  ["Melhorias internas", ["refactor", "perf", "style"]],
  ["Testes", ["test", "tests"]],
  ["Documentação", ["docs", "doc"]],
  ["Manutenção", ["chore", "build", "ci"]],
];
const OTHERS = "Outros";

/** Separa "feat(api)!: texto" em tipo e texto. */
function classify(subject: string) {
  const [, type, scope, text] = /^(\w+)(?:\(([^)]*)\))?!?:\s*(.+)$/.exec(subject) ?? [];
  const title = TYPES.find(([, types]) => types.includes(type?.toLowerCase()))?.[0];
  return title ? { title, text: scope ? `${scope}: ${text}` : text } : { title: OTHERS, text: subject };
}

export const shortDate = (seconds: number) =>
  new Date(seconds * 1000).toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit" });

export const manyDays = (period: Period) => period === "week" || period === "year";

/** "de 10/12/2026" ou, em mais de um dia, "de 07/12 a 11/12/2026". */
export function periodLabel(period: Period, now: Date) {
  const { since, until } = range(period, now);
  return manyDays(period)
    ? `de ${shortDate(since)} a ${shortDate(until - 1)}/${now.getFullYear()}`
    : `de ${shortDate(since)}/${new Date(since * 1000).getFullYear()}`;
}

/** Resumo em Markdown, por repositório e tipo de commit. Em mais de um dia, cada item leva a data. */
export function summarize(repos: Repo[], period: Period, now: Date) {
  const title = `Diário ${periodLabel(period, now)}`;

  const sections = repos.map((repo) => {
    const commits = repo.commits.map((c) => ({ ...c, ...classify(c.subject) }));
    const groups = [...TYPES.map(([t]) => t), OTHERS].flatMap((group) => {
      const items = commits.filter((c) => c.title === group);
      if (!items.length) return [];
      return [`**${group}**\n${items.map((c) => `- ${c.text}${manyDays(period) ? ` (${shortDate(c.time)})` : ""}`).join("\n")}`];
    });
    return [`## ${repo.name}`, ...groups].join("\n\n");
  });
  return [`# ${title}`, ...sections].join("\n\n") + "\n";
}

/** Só a hora quando o período é um dia. */
export function when(seconds: number, period: Period) {
  const date = new Date(seconds * 1000);
  const time = date.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  if (period === "year") return shortDate(seconds);
  if (period === "week") return `${date.toLocaleDateString("pt-BR", { weekday: "short" }).replace(".", "")} ${time}`;
  return time;
}
