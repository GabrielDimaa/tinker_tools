import { useMemo, useState } from "react";
import { type CharSet, type KeyFormat, key, password, strength } from "../secrets.ts";
import { CopyButton } from "../ui/CopyButton.tsx";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import type { Tool, ViewProps } from "./types.ts";

const MODES = [
  ["password", "Senha"],
  ["key", "Chave"],
] as const;

const CHARSETS: [CharSet, string][] = [
  ["upper", "Maiúsculas"],
  ["lower", "Minúsculas"],
  ["digits", "Números"],
  ["symbols", "Símbolos"],
];

const SIZES = [
  ["128", "128 bits"],
  ["256", "256 bits"],
  ["512", "512 bits"],
] as const;

const FORMATS = [
  ["hex", "Hex"],
  ["base64", "Base64"],
  ["base64url", "Base64url"],
] as const;

function View({ mode = "password", setMode }: ViewProps) {
  const [length, setLength] = useState(20);
  const [sets, setSets] = useState<CharSet[]>(["upper", "lower", "digits", "symbols"]);
  const [noSimilar, setNoSimilar] = useState(false);
  const [bits, setBits] = useState<(typeof SIZES)[number][0]>("256");
  const [format, setFormat] = useState<KeyFormat>("hex");
  const [run, setRun] = useState(0);

  const list = useMemo(
    () =>
      mode === "key"
        ? [key(+bits, format)]
        : sets.length
          ? Array.from({ length: 5 }, () => password(length, sets, noSimilar))
          : [],
    // `run` gera de novo com as mesmas opções.
    [mode, length, sets, noSimilar, bits, format, run],
  );

  const toggle = (set: CharSet, on: boolean) =>
    setSets(CHARSETS.map(([id]) => id).filter((id) => (id === set ? on : sets.includes(id))));

  return (
    <>
      <div className="options">
        <Segmented<string> label="Tipo" value={mode} options={MODES} onChange={setMode} />
        {mode === "key" ? (
          <>
            <Segmented label="Tamanho" value={bits} options={SIZES} onChange={setBits} />
            <Segmented label="Formato" value={format} options={FORMATS} onChange={setFormat} />
          </>
        ) : (
          <>
            <label className="field">
              Tamanho: {length}
              <input type="range" min={8} max={64} value={length} onChange={(e) => setLength(+e.target.value)} />
            </label>
            <fieldset className="checks">
              <legend>Caracteres</legend>
              {CHARSETS.map(([id, label]) => (
                <label key={id}>
                  <input type="checkbox" checked={sets.includes(id)} onChange={(e) => toggle(id, e.target.checked)} />
                  {label}
                </label>
              ))}
              <label title="Sem 0, O, 1, l e I">
                <input type="checkbox" checked={noSimilar} onChange={(e) => setNoSimilar(e.target.checked)} />
                Sem parecidos
              </label>
            </fieldset>
          </>
        )}
        <button className="primary" onClick={() => setRun(run + 1)}>
          Gerar
        </button>
      </div>
      {list.length ? (
        <section className="results">
          <header>
            <span>
              {mode === "key"
                ? bits === "512"
                  ? "Serve como segredo de HMAC ou de JWT (HS512)."
                  : `Serve como segredo de HMAC, de JWT (HS256) ou como chave AES-${bits}.`
                : `Força: ${strength(length, sets, noSimilar)} bits`}
            </span>
            {mode === "password" && <CopyButton text={list.join("\n")} label="Copiar todas" className="secondary" />}
          </header>
          <ul>
            {list.map((text, i) => (
              <li key={i}>
                <code>{text}</code>
                <CopyButton text={text} />
              </li>
            ))}
          </ul>
        </section>
      ) : (
        <ErrorMessage>Escolha pelo menos um tipo de caractere.</ErrorMessage>
      )}
    </>
  );
}

export const secrets: Tool = {
  id: "secrets",
  name: "Senhas e chaves",
  icon: "lock",
  description: "Senhas e segredos aleatórios",
  group: "Gerar",
  keywords: ["password", "senha", "segredo", "secret", "token", "aleatório"],
  actions: [
    { mode: "password", label: "Gerar senha", keywords: ["password"] },
    { mode: "key", label: "Gerar chave", keywords: ["secret", "segredo"] },
  ],
  View,
};
