import { useState } from "react";
import { applyTheme, loadTheme } from "../theme.ts";
import { Segmented } from "../ui/Segmented.tsx";
import type { Tool, ViewProps } from "./types.ts";

const THEMES = [
  ["system", "Do sistema", "monitor"],
  ["light", "Claro", "sun"],
  ["dark", "Escuro", "moon"],
] as const;

function View({ open }: ViewProps) {
  const [theme, setTheme] = useState(loadTheme);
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
  description: "Tema do app",
  footer: true,
  keywords: ["tema", "claro", "escuro", "dark", "settings", "preferências"],
  View,
};
