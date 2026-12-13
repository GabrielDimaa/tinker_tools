import { useState } from "react";
import { CopyButton } from "../ui/CopyButton.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import { useCommand } from "../useCommand.ts";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import type { Tool, ViewProps } from "./types.ts";

const VERSIONS = [
  ["v7", "v7"],
  ["v4", "v4"],
  ["v1", "v1"],
  ["nil", "Nil"],
] as const;

const FORMATS = [
  ["hyphenated", "Com hífens"],
  ["simple", "Sem hífens"],
  ["upper", "Maiúsculas"],
  ["braced", "Com chaves"],
] as const;

function View({ mode = "v7", setMode }: ViewProps) {
  const [format, setFormat] = useState<(typeof FORMATS)[number][0]>("hyphenated");
  const [count, setCount] = useState("10");
  const [run, setRun] = useState(0);
  const valid = /^\d{1,4}$/.test(count) && +count >= 1 && +count <= 1000;
  const { data = [], error } = useCommand<string[]>(
    "uuid_generate",
    valid ? { version: mode, format, count: +count } : null,
    run,
  );

  return (
    <>
      <form
        className="options"
        onSubmit={(e) => {
          e.preventDefault();
          setRun(run + 1);
        }}
      >
        <Segmented<string> label="Versão" value={mode} options={VERSIONS} onChange={setMode} />
        <label className="field">
          Quantidade
          <input
            type="number"
            min={1}
            max={1000}
            required
            value={count}
            onChange={(e) => setCount(e.target.value)}
          />
        </label>
        <Segmented label="Formato" value={format} options={FORMATS} onChange={setFormat} />
        <button className="primary">Gerar</button>
      </form>
      {!valid || error ? (
        <ErrorMessage>
          {error ?? "A quantidade deve ficar entre 1 e 1000."}
        </ErrorMessage>
      ) : (
        <section className="results">
          <header>
            <span>{data.length === 1 ? "1 gerado" : `${data.length} gerados`}</span>
            <CopyButton text={data.join("\n")} label="Copiar todos" className="secondary" />
          </header>
          <ul>
            {data.map((id, i) => (
              <li key={i}>
                <code>{id}</code>
                <CopyButton text={id} />
              </li>
            ))}
          </ul>
        </section>
      )}
    </>
  );
}

export const uuid: Tool = {
  id: "uuid",
  name: "UUID",
  icon: "uuid",
  description: "Gerar identificadores, um ou em lote",
  group: "Gerar",
  keywords: ["guid", "identificador", "gerar"],
  actions: [
    { mode: "v7", label: "Gerar v7", keywords: ["guid"] },
    { mode: "v4", label: "Gerar v4", keywords: ["guid"] },
    { mode: "v1", label: "Gerar v1", keywords: ["guid"] },
  ],
  View,
};
