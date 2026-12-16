import { useEffect, useState } from "react";
import { CopyButton } from "../ui/CopyButton.tsx";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import { parseTimestamp, timestampRows, type Unit } from "./timestamp.ts";
import type { Tool } from "./types.ts";

const UNITS = [
  ["s", "Segundos"],
  ["ms", "Milissegundos"],
] as const;

const current = (unit: Unit) => String(unit === "s" ? Math.floor(Date.now() / 1000) : Date.now());

function View() {
  const [unit, setUnit] = useState<Unit>("s");
  const [value, setValue] = useState(() => current("s"));
  const [now, setNow] = useState(Date.now);

  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, []);

  let rows: [string, string][] = [];
  let error: string | undefined;
  if (value.trim()) {
    try {
      rows = timestampRows(parseTimestamp(value, unit), now);
    } catch (e) {
      error = (e as Error).message;
    }
  }

  return (
    <>
      <div className="options">
        <label className="field">
          Timestamp ou data
          <input
            type="text"
            size={24}
            value={value}
            placeholder="1765900800 ou 2025-12-16T13:00:00-03:00"
            onChange={(e) => setValue(e.target.value)}
          />
        </label>
        <Segmented label="Unidade" value={unit} options={UNITS} onChange={setUnit} />
        <button className="secondary" onClick={() => setValue(current(unit))}>
          Agora
        </button>
      </div>
      {error ? (
        <ErrorMessage>{error}</ErrorMessage>
      ) : (
        rows.length > 0 && (
          <section className="results wide">
            <ul>
              {rows.map(([name, text]) => (
                <li key={name}>
                  <span>{name}</span>
                  <code>{text}</code>
                  <CopyButton text={text} />
                </li>
              ))}
            </ul>
          </section>
        )
      )}
    </>
  );
}

export const timestamp: Tool = {
  id: "timestamp",
  name: "Timestamp",
  icon: "clock",
  description: "Converter Unix timestamp e data",
  group: "Converter",
  keywords: ["unix", "epoch", "data", "hora"],
  View,
};
