import { useState } from "react";
import { CopyButton } from "../ui/CopyButton.tsx";
import { InputPane } from "../ui/Panes.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import { useCommand } from "../useCommand.ts";
import type { Tool } from "./types.ts";

const ALGORITHMS = [
  ["md5", "MD5"],
  ["sha1", "SHA-1"],
  ["sha256", "SHA-256"],
  ["sha512", "SHA-512"],
] as const;

const ENCODINGS = [
  ["hex", "Hex"],
  ["base64", "Base64"],
] as const;

function View() {
  const [text, setText] = useState("");
  const [key, setKey] = useState("");
  const [encoding, setEncoding] = useState<(typeof ENCODINGS)[number][0]>("hex");
  const { data, args } = useCommand<Record<(typeof ALGORITHMS)[number][0], string>>("hash_text", {
    text,
    key,
    base64: encoding === "base64",
  });

  return (
    <>
      <InputPane label="Texto" value={text} onChange={setText} />
      <div className="options">
        <label className="field">
          Chave (HMAC)
          <input type="text" value={key} onChange={(e) => setKey(e.target.value)} placeholder="Opcional" spellCheck={false} />
        </label>
        <Segmented label="Formato" value={encoding} options={ENCODINGS} onChange={setEncoding} />
      </div>
      <section className="results wide">
        <ul>
          {ALGORITHMS.map(([id, name]) => (
            <li key={id}>
              {/* O rótulo segue a resposta, que pode ser a anterior enquanto a nova não chega. */}
              <span>{args?.key ? `HMAC-${name.replace("-", "")}` : name}</span>
              <code>{data?.[id]}</code>
              <CopyButton text={data?.[id] ?? ""} />
            </li>
          ))}
        </ul>
      </section>
      <p className="note">MD5 e SHA-1 servem para conferir arquivos, não para proteger dados ou senhas.</p>
    </>
  );
}

export const hash: Tool = {
  id: "hash",
  name: "Hash",
  icon: "fingerprint",
  description: "MD5, SHA e HMAC",
  group: "Gerar",
  keywords: ["md5", "sha1", "sha-1", "sha256", "sha-256", "sha512", "sha-512", "checksum", "hmac", "assinatura", "webhook"],
  View,
};
