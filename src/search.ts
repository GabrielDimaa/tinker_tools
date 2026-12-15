const normalize = (s: string) =>
  s
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase();

/** Relevância de um item: 0 esconde, 1 é o melhor resultado. Todos os termos precisam aparecer. */
export function score(query: string, label: string, keywords: string[]): number {
  const search = normalize(query).trim();
  const name = normalize(label);
  const terms = search.split(/\s+/);
  const haystack = normalize([label, ...keywords].join(" "));

  if (!terms.every((t) => haystack.includes(t))) return 0;
  if (name === search) return 1;
  if (name.startsWith(search)) return 0.9;
  // A busca inteira no meio do nome, a partir do início de uma palavra.
  if (` ${name}`.includes(` ${search}`)) return 0.8;
  const words = haystack.split(/\s+/);
  return terms.every((t) => words.some((w) => w.startsWith(t))) ? 0.6 : 0.3;
}
