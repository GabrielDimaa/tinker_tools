import { invoke } from "@tauri-apps/api/core";

const KEY = "tray";

export const loadTray = () => localStorage.getItem(KEY) === "on";

/** Salva só se a bandeja aceitou, para a opção na tela não mentir. */
export async function applyTray(on: boolean) {
  await invoke("tray_set", { enabled: on });
  localStorage.setItem(KEY, on ? "on" : "off");
}
