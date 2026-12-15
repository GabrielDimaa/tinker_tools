export type Release = { version: string; date: string; items: string[] };

/** Lê o CHANGELOG.md: `## 1.2.0 (14/12/2026)` abre uma versão e cada `- ` é uma novidade. */
export function parse(markdown: string): Release[] {
  const releases: Release[] = [];
  for (const line of markdown.split(/\r?\n/)) {
    const head = /^## +(\d+\.\d+\.\d+)(?: +\((.+)\))?/.exec(line);
    if (head) releases.push({ version: head[1], date: head[2] ?? "", items: [] });
    else if (line.startsWith("- ")) releases.at(-1)?.items.push(line.slice(2).trim());
  }
  return releases;
}

const compare = (a: string, b: string) => {
  const [x, y] = [a, b].map((v) => v.split(".").map(Number));
  return x.map((n, i) => n - (y[i] ?? 0)).find((d) => d !== 0) ?? 0;
};

/** As versões depois de `seen` até `current`, inclusive, que tenham alguma novidade. */
export const news = (releases: Release[], seen: string, current: string) =>
  releases.filter((r) => r.items.length && compare(r.version, seen) > 0 && compare(r.version, current) <= 0);
