import { getCurrentWindow } from "@tauri-apps/api/window";

export type Theme = "system" | "light" | "dark";
const KEY = "theme";

export function loadTheme(): Theme {
  const saved = localStorage.getItem(KEY);
  return saved === "light" || saved === "dark" ? saved : "system";
}

export function applyTheme(theme: Theme) {
  localStorage.setItem(KEY, theme);
  document.documentElement.style.colorScheme = theme === "system" ? "light dark" : theme;
  // Acompanha o tema também na barra de título; se falhar, só ela fica diferente.
  getCurrentWindow()
    .setTheme(theme === "system" ? null : theme)
    .catch(console.error);
}
