import { useState } from "react";
import { InputPane, OutputPane } from "../ui/Panes.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import { useCommand } from "../useCommand.ts";
import type { Tool, ViewProps } from "./types.ts";

const MODES = [
  ["format", "Formatar"],
  ["minify", "Minificar"],
] as const;

function View({ mode = "format", setMode }: ViewProps) {
  const [text, setText] = useState("");
  const { data, error } = useCommand<string>(`xml_${mode}`, text.trim() ? { text } : null);

  return (
    <>
      <div className="options">
        <Segmented<string> label="Ação" value={mode} options={MODES} onChange={setMode} />
      </div>
      <div className="panes">
        <InputPane label="Entrada" value={text} onChange={setText} />
        <OutputPane label="Resultado" value={data} error={error} language="xml" />
      </div>
    </>
  );
}

export const xml: Tool = {
  id: "xml",
  name: "XML",
  icon: "code",
  description: "Formatar, minificar e validar",
  group: "Converter",
  keywords: ["validar"],
  actions: [
    { mode: "format", label: "Formatar", keywords: ["beautify", "pretty", "soap"] },
    { mode: "minify", label: "Minificar", keywords: ["compactar"] },
  ],
  View,
};
