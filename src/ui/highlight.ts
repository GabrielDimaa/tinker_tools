import { sqlWords } from "./sql-syntax.ts";

export type Language = "json" | "sql" | "xml";
/** Um trecho do texto original. Sem `kind`, fica na cor normal. */
export type Part = { text: string; kind?: "key" | "string" | "number" | "literal" | "keyword" | "attribute" | "comment" };

// shortcut: acima disto o texto sai sem cor, porque cada trecho vira um elemento na tela; se fizer falta, colorir só a parte visível.
export const LIMIT = 50_000;

// Comentário, CDATA ou tag inteira; dentro da tag, o nome e cada atributo.
const XML_MARKUP = /<!--[\s\S]*?(?:-->|$)|<!\[CDATA\[[\s\S]*?(?:\]\]>|$)|<[/?!]?(?:"[^"]*"|'[^']*'|[^'">])*>?/g;
const XML_PART = /^<[/?!]?([^\s/>]+)|([^\s=/>]+)(\s*=\s*)("[^"]*"|'[^']*')/g;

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
  } else if (language === "xml") {
    for (const tag of text.matchAll(XML_MARKUP)) {
      if (/^<(!--|!\[CDATA\[)/.test(tag[0])) {
        if (tag[0].startsWith("<!--")) add(tag.index, { text: tag[0], kind: "comment" });
        continue;
      }
      for (const m of tag[0].matchAll(XML_PART)) {
        const at = tag.index + m.index;
        if (m[1]) add(at + m[0].indexOf(m[1]), { text: m[1], kind: "key" });
        else {
          add(at, { text: m[2], kind: "attribute" });
          add(at + m[2].length + m[3].length, { text: m[4], kind: "string" });
        }
      }
    }
  } else {
    for (const m of text.matchAll(JSON_TOKEN)) {
      if (m[1]) add(m.index, { text: m[1], kind: m[2] ? "key" : "string" });
      else add(m.index, { text: m[0], kind: /^[tfn]/.test(m[0]) ? "literal" : "number" });
    }
  }
  if (end < text.length) parts.push({ text: text.slice(end) });
  return parts;
}
