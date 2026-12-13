import { useState } from "react";
import { InputPane } from "../ui/Panes.tsx";
import { useCommand } from "../useCommand.ts";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import type { Tool } from "./types.ts";

type Report = {
  format: string;
  total: number;
  differences: { kind: keyof typeof KINDS; path: string; left: string | null; right: string | null }[];
};

const KINDS = { changed: "Alterado", removed: "Removido", added: "Adicionado" };

function View() {
  const [left, setLeft] = useState("");
  const [right, setRight] = useState("");
  const { data, error } = useCommand<Report>("payload_diff", left.trim() && right.trim() ? { left, right } : null);

  return (
    <>
      <div className="panes">
        <InputPane label="Original" value={left} onChange={setLeft} placeholder="JSON ou XML" />
        <InputPane label="Novo" value={right} onChange={setRight} placeholder="JSON ou XML" />
      </div>
      {error && (
        <ErrorMessage>
          {error}
        </ErrorMessage>
      )}
      {data && (
        <section className="results diff">
          <header>
            <span role="status">
              {data.total === 0
                ? `Os dois ${data.format} são equivalentes.`
                : data.total === 1
                  ? "1 diferença"
                  : `${data.total} diferenças`}
              {data.total > data.differences.length && `, mostrando as primeiras ${data.differences.length}`}
            </span>
          </header>
          {data.total > 0 && (
            <ul>
              {data.differences.map((d) => (
                <li key={d.kind + d.path}>
                  <span>{KINDS[d.kind]}</span>
                  <code>{d.path}</code>
                  <div>
                    {d.left !== null && <del>{d.left || "(vazio)"}</del>}
                    {d.right !== null && <ins>{d.right || "(vazio)"}</ins>}
                  </div>
                </li>
              ))}
            </ul>
          )}
        </section>
      )}
      <p className="note">A ordem dos campos não conta. A ordem dos itens de uma lista conta.</p>
    </>
  );
}

export const diff: Tool = {
  id: "diff",
  name: "Comparar payloads",
  icon: "columns",
  description: "Diferenças entre dois JSONs ou XMLs",
  group: "Consultar",
  keywords: ["diff", "comparador", "json", "xml", "diferença"],
  View,
};
