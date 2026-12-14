import { Channel, invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { Icon } from "./ui/Icon.tsx";

const INTERVAL = 2 * 60 * 60 * 1000;

/** Faixa no topo da janela, só quando há versão nova. */
export function UpdateBanner() {
  const [version, setVersion] = useState<string>();
  const [percent, setPercent] = useState<number>();
  const [error, setError] = useState<string>();
  const confirm = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    // Sem internet, ou enquanto os instaladores são gerados, tenta de novo na próxima.
    const check = () =>
      invoke<string | null>("update_check").then((found) => found && setVersion(found), console.warn);
    check();
    const timer = setInterval(check, INTERVAL);
    return () => clearInterval(timer);
  }, []);

  const install = async () => {
    setError(undefined);
    setPercent(0);
    const progress = new Channel<number>();
    progress.onmessage = setPercent;
    // Quando dá certo, o app fecha e esta chamada não volta.
    await invoke("update_install", { progress }).catch((e) => {
      setError(String(e));
      setPercent(undefined);
    });
  };

  const start = async () => {
    const { port } = await invoke<{ port: number | null }>("mock_status");
    if (port) confirm.current?.showModal();
    else install();
  };

  if (!version) return null;
  const busy = percent !== undefined;

  return (
    <div className={error ? "update failed" : "update"}>
      <Icon name={error ? "alert" : "download"} />
      <span role="status" title={error}>
        {busy
          ? percent < 100
            ? `Baixando a versão ${version}...`
            : `Instalando a versão ${version}...`
          : error
            ? "Não foi possível atualizar"
            : `Versão ${version} disponível`}
      </span>
      {busy ? (
        <>
          {percent < 100 && `${percent}%`}
          <progress max={100} value={percent} aria-label="Download" />
        </>
      ) : (
        <button onClick={start}>{error ? "Tentar de novo" : "Atualizar"}</button>
      )}
      <dialog ref={confirm} className="modal" aria-labelledby="update-title">
        <form
          method="dialog"
          onSubmit={(e) => {
            if ((e.nativeEvent as SubmitEvent).submitter?.className === "primary") install();
          }}
        >
          <h2 id="update-title">Atualizar para a versão {version}?</h2>
          <p className="note">
            O MockServer está rodando. Atualizar encerra o servidor e apaga o log de requisições. As regras continuam
            salvas.
          </p>
          <footer>
            <span className="space" />
            <button className="secondary">Cancelar</button>
            <button className="primary">Atualizar</button>
          </footer>
        </form>
      </dialog>
    </div>
  );
}
