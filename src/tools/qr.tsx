import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import { Icon } from "../ui/Icon.tsx";
import { InputPane } from "../ui/Panes.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import { useCommand } from "../useCommand.ts";
import type { Tool, ViewProps } from "./types.ts";

type Qr = { svg: string; size: number };

const MODES = [
  ["text", "Texto"],
  ["wifi", "Wi-Fi"],
] as const;

const SECURITY = [
  ["wpa", "WPA"],
  ["wep", "WEP"],
  ["open", "Aberta"],
] as const;

// Pixels por módulo no PNG: nítido na tela e impresso.
const SCALE = 12;

const source = (svg: string) => `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;

async function png({ svg, size }: Qr) {
  const image = new Image();
  image.src = source(svg);
  await image.decode();
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size * SCALE;
  const context = canvas.getContext("2d");
  if (!context) throw new Error("Não foi possível gerar a imagem.");
  context.imageSmoothingEnabled = false;
  context.drawImage(image, 0, 0, canvas.width, canvas.height);
  return new Promise<Blob>((resolve, reject) =>
    canvas.toBlob((blob) => (blob ? resolve(blob) : reject(new Error("Não foi possível gerar a imagem."))), "image/png"),
  );
}

function View({ mode = "text", setMode }: ViewProps) {
  const [text, setText] = useState("");
  const [ssid, setSsid] = useState("");
  const [password, setPassword] = useState("");
  const [security, setSecurity] = useState<(typeof SECURITY)[number][0]>("wpa");
  const wifi = mode === "wifi";
  const { data, error } = useCommand<Qr>(
    wifi ? "qr_wifi" : "qr_text",
    wifi ? (ssid ? { ssid, password, security } : null) : text ? { text } : null,
  );

  // O aviso de "copiado" ou "salvo" vale só para o QR que estava na tela.
  const [status, setStatus] = useState<{ text: string; failed?: boolean }>();
  useEffect(() => setStatus(undefined), [data]);

  const act = (run: (qr: Qr) => Promise<string>) => () =>
    data &&
    run(data).then(
      (text) => setStatus({ text }),
      (e) => setStatus({ text: e instanceof Error ? e.message : String(e), failed: true }),
    );
  const copy = act(async (qr) => {
    await navigator.clipboard.write([new ClipboardItem({ "image/png": png(qr) })]);
    return "Imagem copiada.";
  });
  const save = (svg: boolean) =>
    act(async (qr) => {
      const bytes = svg ? new TextEncoder().encode(qr.svg) : new Uint8Array(await (await png(qr)).arrayBuffer());
      const name = await invoke<string>("qr_save", { svg, bytes: Array.from(bytes) });
      return `Salvo em Downloads como ${name}.`;
    });

  return (
    <>
      <div className="options">
        <Segmented<string> label="Tipo" value={mode} options={MODES} onChange={setMode} />
        {wifi && <Segmented label="Segurança" value={security} options={SECURITY} onChange={setSecurity} />}
      </div>
      <div className="panes">
        {wifi ? (
          <section className="pane" aria-label="Rede">
            <header>
              <span>Rede</span>
            </header>
            <div className="fields">
              <label className="field">
                Nome da rede
                <input type="text" value={ssid} onChange={(e) => setSsid(e.target.value)} spellCheck={false} />
              </label>
              {security !== "open" && (
                <label className="field">
                  Senha
                  <input
                    type="text"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    spellCheck={false}
                    autoComplete="off"
                  />
                </label>
              )}
            </div>
          </section>
        ) : (
          <InputPane label="Texto ou link" value={text} onChange={setText} placeholder="https://exemplo.com.br" />
        )}
        <section className="pane qr-pane" aria-label="QR Code">
          <header>
            <span>QR Code</span>
            <div>
              <button disabled={!data} onClick={copy} title="Copiar a imagem">
                <Icon name="copy" />
                <span className="copy-label">Copiar</span>
              </button>
              <button disabled={!data} onClick={save(false)} title="Salvar em Downloads">
                <Icon name="download" />
                PNG
              </button>
              <button disabled={!data} onClick={save(true)} title="Salvar em Downloads">
                <Icon name="download" />
                SVG
              </button>
            </div>
          </header>
          {error ? (
            <ErrorMessage>{error}</ErrorMessage>
          ) : (
            <div className="qr">
              {data ? (
                <img src={source(data.svg)} alt="QR Code gerado" />
              ) : (
                <p className="note">{wifi ? "Digite o nome da rede." : "Digite um texto ou link."}</p>
              )}
            </div>
          )}
        </section>
      </div>
      {status && (
        <p className={status.failed ? "error" : "note"} role="status">
          {status.text}
        </p>
      )}
    </>
  );
}

export const qr: Tool = {
  id: "qr",
  name: "QR Code",
  icon: "qrCode",
  description: "Texto, link ou Wi-Fi em QR Code",
  group: "Gerar",
  keywords: ["qrcode", "qr", "código", "wifi", "imagem", "link"],
  actions: [
    { mode: "text", label: "QR Code de texto ou link", keywords: ["url"] },
    { mode: "wifi", label: "QR Code de Wi-Fi", keywords: ["rede", "senha"] },
  ],
  View,
};
