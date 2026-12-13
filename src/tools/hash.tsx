import { useState } from "react";
import { CopyButton } from "../ui/CopyButton.tsx";
import { InputPane } from "../ui/Panes.tsx";
import { useCommand } from "../useCommand.ts";
import type { Tool } from "./types.ts";

const ALGORITHMS = [
  ["md5", "MD5"],
  ["sha1", "SHA-1"],
  ["sha256", "SHA-256"],
  ["sha512", "SHA-512"],
] as const;

function View() {
  const [text, setText] = useState("");
  const { data } = useCommand<Record<(typeof ALGORITHMS)[number][0], string>>("hash_text", { text });

  return (
    <>
      <InputPane label="Texto" value={text} onChange={setText} />
      <section className="results">
        <ul>
          {ALGORITHMS.map(([id, name]) => (
            <li key={id}>
              <span>{name}</span>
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
  description: "MD5, SHA-1, SHA-256 e SHA-512",
  group: "Gerar",
  keywords: ["md5", "sha1", "sha-1", "sha256", "sha-256", "sha512", "sha-512", "checksum"],
  View,
};
