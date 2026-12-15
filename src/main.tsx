import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.tsx";
import { applyTheme, loadTheme } from "./theme.ts";
import { applyTray, loadTray } from "./tray.ts";
import "./styles.css";

applyTheme(loadTheme());
// Se a bandeja falhar, a opção desmarca, para ninguém fechar a janela achando que o MockServer segue rodando.
if (loadTray()) applyTray(true).catch((e) => {
  localStorage.setItem("tray", "off");
  console.error(e);
});

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
