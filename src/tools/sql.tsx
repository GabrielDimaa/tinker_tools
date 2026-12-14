import { useMemo, useState } from "react";
import { InputPane, OutputPane } from "../ui/Panes.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import { upperSyntax } from "../ui/sql-syntax.ts";
import { useCommand } from "../useCommand.ts";
import type { Tool, ViewProps } from "./types.ts";

const MODES = [
  ["format", "Formatar"],
  ["minify", "Minificar"],
] as const;

const DIALECTS = [
  ["generic", "Padrão"],
  ["postgresql", "PostgreSQL"],
  ["sqlserver", "SQL Server"],
] as const;

function View({ mode = "format", setMode }: ViewProps) {
  const [text, setText] = useState("");
  const [dialect, setDialect] = useState<(typeof DIALECTS)[number][0]>("generic");
  const { data, error } = useCommand<string>(`sql_${mode}`, text.trim() ? { text, dialect } : null);

  // O texto colado pode ser enorme: só refaz quando o resultado muda.
  const result = useMemo(() => (data && mode === "format" ? upperSyntax(data) : data), [data, mode]);

  return (
    <>
      <div className="options">
        <Segmented<string> label="Ação" value={mode} options={MODES} onChange={setMode} />
        <Segmented label="Dialeto" value={dialect} options={DIALECTS} onChange={setDialect} />
      </div>
      <div className="panes">
        <InputPane label="Entrada" value={text} onChange={setText} />
        <OutputPane label="Resultado" value={result} error={error} language="sql" />
      </div>
    </>
  );
}

export const sql: Tool = {
  id: "sql",
  name: "SQL",
  icon: "database",
  description: "Formatar e minificar consultas",
  group: "Converter",
  keywords: ["query", "postgres", "sqlserver"],
  actions: [
    { mode: "format", label: "Formatar", keywords: ["beautify", "pretty"] },
    { mode: "minify", label: "Minificar", keywords: ["compactar"] },
  ],
  View,
};
