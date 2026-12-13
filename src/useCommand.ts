import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

/** `args` são os argumentos que geraram a resposta, que pode ser a anterior enquanto a nova não chega. */
type Result<T> = { data?: T; error?: string; args?: Record<string, unknown> };

/** Executa um comando Rust sempre que os argumentos mudam. `null` limpa o resultado. */
export function useCommand<T>(command: string, args: Record<string, unknown> | null, run = 0): Result<T> {
  const [result, setResult] = useState<Result<T>>({});
  const key = JSON.stringify(args);

  useEffect(() => {
    const current: typeof args = JSON.parse(key);
    if (!current) return setResult({});
    let stale = false; // descarta a resposta de uma digitação anterior
    invoke<T>(command, current).then(
      (data) => stale || setResult({ data, args: current }),
      (error) => stale || setResult({ error: String(error), args: current }),
    );
    return () => {
      stale = true;
    };
  }, [command, key, run]);

  return result;
}
