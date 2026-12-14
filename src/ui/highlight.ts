import { sqlWords } from "./sql-syntax.ts";

export type Language = "json" | "sql";
/** Um trecho do texto original. Sem `kind`, fica na cor normal. */
export type Part = { text: string; kind?: "key" | "string" | "number" | "literal" | "keyword" };

// shortcut: acima disto o texto sai sem cor, porque cada trecho vira um elemento na tela; se fizer falta, colorir só a parte visível.
export const LIMIT = 50_000;

const JSON_TOKEN = /("(?:[^"\\]|\\.)*")(\s*:)?|-?\d[\d.eE+-]*|\b(?:true|false|null)\b/g;

export function highlight(text: string, language: Language): Part[] {
  if (text.length > LIMIT) return [{ text }];
  const parts: Part[] = [];
  let end = 0;
  const add = (from: number, part: Part) => {
    if (from > end) parts.push({ text: text.slice(end, from) });
    parts.push(part);
    end = from + part.text.length;
  };
  if (language === "sql") {
    for (const word of sqlWords(text)) if (word.reserved) add(word.index, { text: word.text, kind: "keyword" });
  } else {
    for (const m of text.matchAll(JSON_TOKEN)) {
      if (m[1]) add(m.index, { text: m[1], kind: m[2] ? "key" : "string" });
      else add(m.index, { text: m[0], kind: /^[tfn]/.test(m[0]) ? "literal" : "number" });
    }
  }
  if (end < text.length) parts.push({ text: text.slice(end) });
  return parts;
}
