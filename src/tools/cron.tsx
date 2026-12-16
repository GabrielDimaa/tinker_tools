import { useEffect, useState } from "react";
import { CopyButton } from "../ui/CopyButton.tsx";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import { describeCron, nextRuns, parseCron, type Field } from "./cron.ts";
import type { Tool } from "./types.ts";

const PRESETS = [
  ["*/5 * * * *", "A cada 5 minutos"],
  ["0 * * * *", "A cada hora"],
  ["0 0 * * *", "Todo dia à meia-noite"],
  ["0 9 * * 1-5", "Às 9h, de segunda a sexta"],
  ["0 0 * * 0", "Domingo à meia-noite"],
  ["0 0 1 * *", "Dia 1 de cada mês"],
  ["0 0 1 1 *", "1º de janeiro"],
] as const;

const DATE = new Intl.DateTimeFormat("pt-BR", {
  weekday: "short",
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
  hour: "2-digit",
  minute: "2-digit",
});

function View() {
  const [value, setValue] = useState("0 9 * * 1-5");
  const [now, setNow] = useState(Date.now);

  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 30_000);
    return () => clearInterval(timer);
  }, []);

  let fields: Field[] = [];
  let error: string | undefined;
  if (value.trim()) {
    try {
      fields = parseCron(value);
    } catch (e) {
      error = (e as Error).message;
    }
  }
  const next = fields.length ? nextRuns(fields, new Date(now), 5).map((d) => DATE.format(d)) : [];

  return (
    <>
      <div className="options">
        <label className="field">
          Expressão
          <input type="text" size={24} value={value} placeholder="*/5 * * * *" onChange={(e) => setValue(e.target.value)} />
        </label>
        <label className="field">
          Exemplos
          <select value="" onChange={(e) => setValue(e.target.value)}>
            <option value="" disabled>
              Escolher
            </option>
            {PRESETS.map(([expr, name]) => (
              <option key={expr} value={expr}>
                {name}
              </option>
            ))}
          </select>
        </label>
      </div>
      {error && <ErrorMessage>{error}</ErrorMessage>}
      {fields.length > 0 && (
        <>
          <dl className="facts">
            <div>
              <dt>Descrição</dt>
              <dd>{describeCron(fields)}</dd>
            </div>
          </dl>
          <section className="results wide">
            <header>Campos</header>
            <ul>
              {fields.map(({ name, part, meaning }) => (
                <li key={name}>
                  <span>{name}</span>
                  <code>{part}</code>
                  <span className="meaning">{meaning}</span>
                </li>
              ))}
            </ul>
          </section>
          <section className="results wide">
            <header>Próximas execuções (horário local)</header>
            {next.length ? (
              <ul>
                {next.map((date) => (
                  <li key={date}>
                    <code>{date}</code>
                    <CopyButton text={date} />
                  </li>
                ))}
              </ul>
            ) : (
              <ErrorMessage>Essa data nunca acontece.</ErrorMessage>
            )}
          </section>
        </>
      )}
    </>
  );
}

export const cron: Tool = {
  id: "cron",
  name: "Cron",
  icon: "calendar",
  description: "Explicar expressão cron e próximas execuções",
  group: "Converter",
  keywords: ["cron", "crontab", "agendamento", "schedule", "expressão"],
  View,
};
