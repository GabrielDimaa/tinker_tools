import { useState } from "react";
import { applyTheme, loadTheme } from "../theme.ts";
import { applyTray, loadTray } from "../tray.ts";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import type { Tool, ViewProps } from "./types.ts";

const THEMES = [
  ["system", "Do sistema", "monitor"],
  ["light", "Claro", "sun"],
  ["dark", "Escuro", "moon"],
] as const;

function View({ open }: ViewProps) {
  const [theme, setTheme] = useState(loadTheme);
  const [tray, setTray] = useState(loadTray);
  const [error, setError] = useState("");
  return (
    <div className="stack">
      <Segmented
        label="Tema"
        value={theme}
        options={THEMES}
        onChange={(t) => {
          setTheme(t);
          applyTheme(t);
        }}
      />
      <label className="check">
        <input
          type="checkbox"
          checked={tray}
          onChange={(e) => {
            const on = e.target.checked;
            setError("");
            applyTray(on).then(
              () => setTray(on),
              (e) => setError(String(e)),
            );
          }}
        />
        <span>
          Manter na bandeja ao fechar
          <br />
          <span className="note">O MockServer continua respondendo com a janela fechada, inclusive pela URL pública, se houver uma.</span>
        </span>
      </label>
      {error && <ErrorMessage>{error}</ErrorMessage>}
      <button className="secondary" onClick={() => open("about")}>
        Sobre o Tinker Tools
      </button>
    </div>
  );
}

export const settings: Tool = {
  id: "settings",
  name: "Configurações",
  icon: "gear",
  description: "Tema e bandeja do app",
  footer: true,
  keywords: ["tema", "claro", "escuro", "dark", "settings", "preferências", "bandeja", "tray", "segundo plano"],
  View,
};
