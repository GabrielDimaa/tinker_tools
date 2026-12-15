export type Reply = { status: number; headers: [string, string][]; body: string; delayMs: number };
export type Rule = { id: string; method: string; path: string; replies: Reply[] };
export type Config = { port: number; expose: boolean; publicUrl: string; notify: boolean; rules: Rule[] };

/** Uma linha por header, no formato "Nome: valor". */
export const headersToText = (headers: [string, string][]) => headers.map(([n, v]) => `${n}: ${v}`).join("\n");

/** Linha sem dois-pontos vira um nome inválido, que o servidor recusa ao salvar. */
export const textToHeaders = (text: string) =>
  text
    .split("\n")
    .filter((line) => line.trim())
    .map((line): [string, string] => {
      const at = line.indexOf(":");
      return at < 0 ? [line, ""] : [line.slice(0, at).trim(), line.slice(at + 1).trim()];
    });

/** Cor do status no log. Sem regra fica à parte: é uma rota que faltou cadastrar, não um erro simulado. */
export const statusTone = (status: number | null, matched: boolean) =>
  status === null ? "pending" : !matched ? "unmatched" : status < 300 ? "success" : status < 400 ? "redirect" : "failure";

const wait = (ms: number) => (ms ? ` após ${(ms / 1000).toLocaleString("pt-BR")} s` : "");

/** Resumo da regra na lista: "Responde 500, depois 200 após 3 s". */
export const describeRule = ({ replies }: Rule) =>
  `Responde ${replies.map((r) => r.status + wait(r.delayMs)).join(", depois ")}`;
