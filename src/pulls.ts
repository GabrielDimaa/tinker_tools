import { invoke } from "@tauri-apps/api/core";
import { useSyncExternalStore } from "react";
import { type Pulls, describeNews } from "./pulls-news.ts";

type State = { pulls?: Pulls; checkedAt?: Date; error?: string; loading: boolean };

const INTERVAL = 15 * 60 * 1000;

// Fica fora do React porque a verificação continua com outra ferramenta aberta.
let state: State = { loading: false };
const listeners = new Set<() => void>();

function set(next: Partial<State>) {
  state = { ...state, ...next };
  listeners.forEach((notify) => notify());
}

export async function refreshPulls() {
  if (state.loading) return;
  set({ loading: true });
  try {
    const pulls = await invoke<Pulls>("pulls_fetch", {
      mergedSince: new Date(new Date().setHours(0, 0, 0, 0)).toISOString(),
    });
    const now = new Date();
    const news = state.pulls && state.checkedAt && describeNews(state.pulls, state.checkedAt, pulls, now);
    set({ pulls, checkedAt: now, error: undefined });
    // Sem permissão para notificar, a lista na tela continua valendo.
    if (news) await invoke("notify", { title: "Pull requests", body: news }).catch(console.warn);
  } catch (e) {
    set({ error: String(e) });
  } finally {
    set({ loading: false });
  }
}

/** Busca agora e a cada 15 minutos, enquanto o app estiver aberto. */
export function watchPulls() {
  refreshPulls();
  const timer = setInterval(refreshPulls, INTERVAL);
  return () => clearInterval(timer);
}

export const usePulls = () =>
  useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => state,
  );
