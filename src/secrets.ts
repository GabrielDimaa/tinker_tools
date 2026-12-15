// Senhas e chaves com o gerador seguro do sistema (`crypto.getRandomValues`), sem sair da máquina.

export const SETS = {
  upper: "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
  lower: "abcdefghijklmnopqrstuvwxyz",
  digits: "0123456789",
  // Sem aspas, barra invertida e espaço, que costumam quebrar arquivos .env e linhas de comando.
  symbols: "!@#$%&*-_=+?",
};
export type CharSet = keyof typeof SETS;

const SIMILAR = /[0O1lI]/g;

/** Número de 0 a `n - 1`, sem viés. */
function pick(n: number) {
  const limit = 2 ** 32 - (2 ** 32 % n);
  const value = new Uint32Array(1);
  do crypto.getRandomValues(value);
  while (value[0] >= limit);
  return value[0] % n;
}

/** Senha com pelo menos um caractere de cada conjunto escolhido. */
export function password(length: number, sets: CharSet[], noSimilar: boolean) {
  const chosen = sets.map((s) => (noSimilar ? SETS[s].replace(SIMILAR, "") : SETS[s]));
  const all = chosen.join("");
  if (!all) throw Error("Escolha pelo menos um tipo de caractere.");
  if (length < chosen.length) throw Error(`A senha precisa de pelo menos ${chosen.length} caracteres.`);
  for (;;) {
    const text = Array.from({ length }, () => all[pick(all.length)]).join("");
    if (chosen.every((set) => [...text].some((c) => set.includes(c)))) return text;
  }
}

/** Força aproximada, em bits. */
export const strength = (length: number, sets: CharSet[], noSimilar: boolean) =>
  Math.floor(length * Math.log2(sets.map((s) => (noSimilar ? SETS[s].replace(SIMILAR, "") : SETS[s])).join("").length));

export type KeyFormat = "hex" | "base64" | "base64url";

export function key(bits: number, format: KeyFormat) {
  const bytes = crypto.getRandomValues(new Uint8Array(bits / 8));
  if (format === "hex") return Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
  const base64 = btoa(String.fromCharCode(...bytes));
  return format === "base64" ? base64 : base64.replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}
