import { useState } from "react";
import { InputPane, OutputPane } from "../ui/Panes.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import { useCommand } from "../useCommand.ts";
import type { Tool, ViewProps } from "./types.ts";

const MODES = [
  ["encode", "Codificar"],
  ["encode-url", "Codificar para URL"],
  ["decode", "Decodificar"],
] as const;

function View({ mode = "encode", setMode }: ViewProps) {
  const [text, setText] = useState("");
  const decoding = mode === "decode";
  const { data, error } = useCommand<string>(
    decoding ? "base64_decode" : "base64_encode",
    text ? (decoding ? { text } : { text, urlSafe: mode === "encode-url" }) : null,
  );

  return (
    <>
      <div className="options">
        <Segmented<string> label="Ação" value={mode} options={MODES} onChange={setMode} />
      </div>
      <div className="panes">
        <InputPane label={decoding ? "Base64" : "Texto"} value={text} onChange={setText} />
        <OutputPane label={decoding ? "Texto" : "Base64"} value={data} error={error} />
      </div>
    </>
  );
}

export const base64: Tool = {
  id: "base64",
  name: "Base64",
  icon: "swap",
  description: "Codificar e decodificar texto",
  group: "Converter",
  keywords: ["b64"],
  actions: [
    { mode: "encode", label: "Codificar", keywords: ["encode"] },
    { mode: "encode-url", label: "Codificar para URL", keywords: ["encode", "base64url"] },
    { mode: "decode", label: "Decodificar", keywords: ["decode"] },
  ],
  View,
};
