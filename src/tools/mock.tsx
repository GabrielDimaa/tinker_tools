import { invoke } from "@tauri-apps/api/core";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { Code } from "../ui/Code.tsx";
import { CopyButton } from "../ui/CopyButton.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import { useCommand } from "../useCommand.ts";
import {
  type Config,
  type Reply,
  type Rule,
  describeRule,
  headersToText,
  statusTone,
  textToHeaders,
} from "./mock-rules.ts";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import { Icon } from "../ui/Icon.tsx";
import type { Tool } from "./types.ts";

type Summary = {
  id: number;
  time: number;
  method: string;
  target: string;
  matched: boolean;
  status: number | null;
  durationMs: number | null;
};
type Status = { port: number | null; tunnelUrl: string | null; requests: Summary[] };
type Detail = {
  headers: [string, string][];
  body: string;
  binary: boolean;
  replyHeaders: [string, string][];
  replyBody: string;
};

const METHODS = ["ANY", "GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"];
const newReply = (): Reply => ({ status: 200, headers: [], body: "", delayMs: 0 });

function View() {
  const [config, setConfig] = useState<Config>();
  const [status, setStatus] = useState<Status>();
  const [error, setError] = useState<string>();
  const [busy, setBusy] = useState<string>();
  const [selected, setSelected] = useState<number>();
  const [editing, setEditing] = useState<Rule>();
  const [configuring, setConfiguring] = useState(false);

  const refresh = () => invoke<Status>("mock_status").then(setStatus);
  const run = async (label: string, command: string) => {
    setBusy(label);
    setError(undefined);
    try {
      await invoke(command);
    } catch (e) {
      setError(String(e));
    }
    await refresh();
    setBusy(undefined);
  };
  const save = async (next: Config) => {
    await invoke("mock_save", { config: next });
    setConfig(next);
  };

  useEffect(() => {
    invoke<Config>("mock_config").then(setConfig, (e) => setError(String(e)));
    refresh();
    const timer = setInterval(refresh, 1000);
    return () => clearInterval(timer);
  }, []);

  const failure = error && (
    <ErrorMessage>
      {error}
    </ErrorMessage>
  );
  if (!config || !status) return failure || null;

  const { port, tunnelUrl, requests } = status;
  const publicUrl = (tunnelUrl ?? config.publicUrl).replace(/\/$/, "");
  const hasSequence = config.rules.some((r) => r.replies.length > 1);

  return (
    <>
      <div className={port ? "mock-bar running" : "mock-bar"}>
        <p role="status">
          <strong>{port ? "Rodando" : "Parado"}</strong>
          <span>{port ? `Recebendo requisições na porta ${port}` : "Inicie para receber requisições"}</span>
        </p>
        <button className="secondary" disabled={!!port} title={port ? "Pare o servidor para configurar" : undefined} onClick={() => setConfiguring(true)}>
          <Icon name="gear" />
          Configurar
        </button>
        <button
          className={port ? "secondary" : "primary"}
          disabled={!!busy}
          onClick={() => (port ? run("stop", "mock_stop") : run("start", "mock_start"))}
        >
          <Icon name={port ? "stop" : "play"} />
          {port ? "Parar" : "Iniciar"}
        </button>
      </div>
      {failure}
      {port && (
        <dl className="addresses">
          <Address label="Nesta máquina" url={`http://localhost:${port}`} />
          <Address label="No Docker" url={`http://host.docker.internal:${port}`} />
          <dt>Pública</dt>
          <dd>
            {publicUrl && (
              <>
                <code>{publicUrl}</code>
                <CopyButton text={publicUrl} className="link" />
              </>
            )}
            {tunnelUrl ? (
              <button className="danger" onClick={() => run("tunnel", "mock_close_tunnel")}>
                Encerrar
              </button>
            ) : (
              <button className="link" disabled={!!busy} onClick={() => run("tunnel", "mock_open_tunnel")}>
                {busy === "tunnel" ? "Criando..." : "Criar URL pública"}
              </button>
            )}
          </dd>
        </dl>
      )}

      <div className="mock">
        <section aria-label="Regras">
          <header>
            <h2>Regras</h2>
            <button
              className="link"
              onClick={() =>
                setEditing({ id: crypto.randomUUID(), method: "POST", path: "/", replies: [newReply()] })
              }
            >
              <Icon name="plus" />
              Nova regra
            </button>
          </header>
          {config.rules.length === 0 && (
            <p className="note">
              Sem regras, o servidor responde 404, mas registra tudo o que chega. Para aceitar qualquer rota, crie uma
              regra com /*.
            </p>
          )}
          <ul className="rules">
            {config.rules.map((rule) => (
              <li key={rule.id}>
                <button onClick={() => setEditing(rule)}>
                  <span data-method={rule.method}>{rule.method}</span>
                  <code>{rule.path}</code>
                  <small>{describeRule(rule)}</small>
                </button>
              </li>
            ))}
          </ul>
          {hasSequence && (
            <button className="link" onClick={() => run("restart", "mock_restart_sequences")}>
              Reiniciar sequências
            </button>
          )}
        </section>

        <section aria-label="Requisições">
          <header>
            <h2>Requisições</h2>
            <button className="link" disabled={!requests.length} onClick={() => run("clear", "mock_clear")}>
              <Icon name="trash" />
              Limpar
            </button>
          </header>
          {requests.length === 0 && (
            <p className="note">
              {port ? "Nenhuma requisição ainda." : "Inicie o servidor para receber requisições."} O log fica só na
              memória e some ao fechar o app.
            </p>
          )}
          <ul className="requests">
            {requests.map((r) => (
              <li key={r.id}>
                <button aria-pressed={r.id === selected} onClick={() => setSelected(r.id)}>
                  <span>{new Date(r.time).toLocaleTimeString("pt-BR")}</span>
                  <span data-method={r.method}>{r.method}</span>
                  <code>{r.target}</code>
                  <code className={`badge ${statusTone(r.status, r.matched)}`}>{describeStatus(r)}</code>
                  <span>{r.durationMs === null ? "" : `${r.durationMs} ms`}</span>
                </button>
              </li>
            ))}
          </ul>
          {requests
            .filter((r) => r.id === selected)
            .map((r) => (
              <RequestDetail key={r.id} request={r} />
            ))}
        </section>
      </div>

      {editing && (
        <RuleDialog
          rule={editing}
          isNew={!config.rules.includes(editing)}
          onClose={() => setEditing(undefined)}
          onSave={(rule) => {
            const exists = config.rules.some((r) => r.id === rule.id);
            const rules = exists ? config.rules.map((r) => (r.id === rule.id ? rule : r)) : [...config.rules, rule];
            return save({ ...config, rules });
          }}
          onDelete={() => save({ ...config, rules: config.rules.filter((r) => r.id !== editing.id) })}
        />
      )}
      {configuring && <ConfigDialog config={config} onSave={save} onClose={() => setConfiguring(false)} />}
    </>
  );
}

function describeStatus({ status, matched, durationMs }: Summary) {
  if (status === null) return durationMs === null ? "aguardando" : "cliente saiu";
  return matched ? status : `${status} sem regra`;
}

function Address({ label, url }: { label: string; url: string }) {
  return (
    <>
      <dt>{label}</dt>
      <dd>
        <code>{url}</code>
        <CopyButton text={url} className="link" />
      </dd>
    </>
  );
}

const TABS = [
  ["body", "Body"],
  ["headers", "Headers"],
  ["reply", "Resposta"],
] as const;

// Vale até fechar o app. Não vai para o disco porque a URL pode ter um token.
let lastOrigin = "http://localhost:3000";

function RequestDetail({ request }: { request: Summary }) {
  const [tab, setTab] = useState<(typeof TABS)[number][0]>("body");
  const [url, setUrl] = useState<string>();
  const [sending, setSending] = useState(false);
  const [result, setResult] = useState<{ ok: boolean; text: string }>();
  // A resposta só existe depois da espera da regra.
  const { data, error } = useCommand<Detail>("mock_request", { id: request.id }, request.durationMs ?? -1);
  const body = tab === "reply" ? data?.replyBody : data?.body;
  const pretty = useCommand<string>("json_format", body ? { text: body } : null);

  const headers = headersToText((tab === "reply" ? data?.replyHeaders : tab === "headers" ? data?.headers : []) ?? []);
  const content = tab === "headers" ? "" : (pretty.data ?? body);

  const resend = async (to: string) => {
    setSending(true);
    setResult(undefined);
    try {
      const r = await invoke<{ status: number; durationMs: number; body: string }>("mock_resend", {
        id: request.id,
        url: to,
      });
      lastOrigin = new URL(to).origin;
      setResult({ ok: r.status < 400, text: `Respondeu ${r.status} em ${r.durationMs} ms\n${r.body}`.trim() });
    } catch (e) {
      setResult({ ok: false, text: String(e) });
    }
    setSending(false);
  };

  return (
    <div className="detail">
      <header>
        <Segmented label="Requisição" value={tab} options={TABS} onChange={setTab} />
        <button
          className="secondary"
          aria-expanded={url !== undefined}
          onClick={() => setUrl(url === undefined ? lastOrigin + request.target : undefined)}
        >
          <Icon name="send" />
          Reenviar
        </button>
      </header>
      {url !== undefined && (
        <form
          onSubmit={(e) => {
            e.preventDefault();
            resend(url);
          }}
        >
          <input
            type="url"
            aria-label="Reenviar para"
            required
            autoFocus
            value={url}
            onChange={(e) => setUrl(e.target.value)}
          />
          <button className="primary" disabled={sending}>
            {sending ? "Enviando..." : "Enviar"}
          </button>
        </form>
      )}
      {result && (
        <pre role="status" className={result.ok ? undefined : "error"}>
          {result.text}
        </pre>
      )}
      {tab === "body" && data?.binary && <p className="note">O corpo não é texto. O reenvio usa os bytes originais.</p>}
      {error ? <p className="error">{error}</p> : (
        <pre tabIndex={0}>
          {headers}
          {headers && content && "\n\n"}
          {content && (pretty.data ? <Code text={content} language="json" /> : content)}
          {!headers && !content && "(vazio)"}
        </pre>
      )}
    </div>
  );
}

type DialogProps = {
  title: string;
  onClose: () => void;
  onSubmit: () => Promise<void>;
  onDelete?: () => Promise<void>;
  children: ReactNode;
};

function FormDialog({ title, onClose, onSubmit, onDelete, children }: DialogProps) {
  const ref = useRef<HTMLDialogElement>(null);
  const [error, setError] = useState<string>();
  useEffect(() => ref.current?.showModal(), []);

  const attempt = (action: () => Promise<void>) =>
    action().then(
      () => ref.current?.close(),
      (e) => setError(String(e)),
    );

  return (
    <dialog ref={ref} className="modal" aria-label={title} onClose={onClose}>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          attempt(onSubmit);
        }}
      >
        <h2>{title}</h2>
        {children}
        {error && (
          <ErrorMessage>
            {error}
          </ErrorMessage>
        )}
        <footer>
          {onDelete && (
            <button type="button" className="danger" onClick={() => attempt(onDelete)}>
              Excluir regra
            </button>
          )}
          <span className="space" />
          <button type="button" className="secondary" onClick={() => ref.current?.close()}>
            Cancelar
          </button>
          <button className="primary">Salvar</button>
        </footer>
      </form>
    </dialog>
  );
}

type RuleDialogProps = {
  rule: Rule;
  isNew: boolean;
  onClose: () => void;
  onSave: (rule: Rule) => Promise<void>;
  onDelete: () => Promise<void>;
};

function RuleDialog({ rule, isNew, onClose, onSave, onDelete }: RuleDialogProps) {
  const [method, setMethod] = useState(rule.method);
  const [path, setPath] = useState(rule.path);
  // Headers ficam como texto enquanto são digitados.
  const [replies, setReplies] = useState(() =>
    rule.replies.map((r) => ({ ...r, headers: headersToText(r.headers), key: crypto.randomUUID() as string })),
  );
  const change = (key: string, patch: Partial<(typeof replies)[number]>) =>
    setReplies(replies.map((r) => (r.key === key ? { ...r, ...patch } : r)));

  return (
    <FormDialog
      title={isNew ? "Nova regra" : "Editar regra"}
      onClose={onClose}
      onDelete={isNew ? undefined : onDelete}
      onSubmit={() =>
        onSave({
          id: rule.id,
          method,
          path: path.trim(),
          replies: replies.map(({ status, headers, body, delayMs }) => ({
            status,
            headers: textToHeaders(headers),
            body,
            delayMs,
          })),
        })
      }
    >
      <div className="row">
        <label className="field">
          Método
          <select data-method={method} value={method} onChange={(e) => setMethod(e.target.value)}>
            {METHODS.map((m) => (
              <option key={m} value={m} data-method={m}>
                {m === "ANY" ? "Qualquer" : m}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          Rota: /clientes/:id aceita um valor, /webhooks/* aceita o resto
          <input type="text" required value={path} onChange={(e) => setPath(e.target.value)} spellCheck={false} />
        </label>
      </div>
      {replies.map((r, i) => (
        <fieldset key={r.key} className="reply">
          <header>
            <strong>
              {replies.length === 1
                ? "Resposta"
                : `${i + 1}ª chamada${i === replies.length - 1 ? " em diante" : ""}`}
            </strong>
            {replies.length > 1 && (
              <button
                type="button"
                className="danger"
                onClick={() => setReplies(replies.filter((x) => x.key !== r.key))}
              >
                Remover
              </button>
            )}
          </header>
          <div className="options">
            <label className="field">
              Status
              <input
                type="number"
                min={200}
                max={599}
                required
                value={r.status || ""}
                onChange={(e) => change(r.key, { status: +e.target.value })}
              />
            </label>
            <label className="field">
              Espera (ms)
              <input
                type="number"
                min={0}
                max={600000}
                required
                value={Number.isNaN(r.delayMs) ? "" : r.delayMs}
                onChange={(e) => change(r.key, { delayMs: e.target.valueAsNumber })}
              />
            </label>
          </div>
          <label className="field">
            Headers, um por linha
            <textarea
              rows={2}
              placeholder="X-Exemplo: valor"
              value={r.headers}
              onChange={(e) => change(r.key, { headers: e.target.value })}
              spellCheck={false}
            />
          </label>
          <label className="field">
            Body
            <textarea
              rows={6}
              placeholder={'{ "id": "{{uuid}}", "pedido": {{request.body.id}} }'}
              value={r.body}
              onChange={(e) => change(r.key, { body: e.target.value })}
              spellCheck={false}
            />
          </label>
        </fieldset>
      ))}
      <div>
        <button
          type="button"
          className="link"
          onClick={() => setReplies([...replies, { ...newReply(), headers: "", key: crypto.randomUUID() }])}
        >
          Adicionar resposta em sequência
        </button>
      </div>
      <p className="note">
        No body e nos headers: <code>{"{{uuid}}"}</code>, <code>{"{{now}}"}</code>,{" "}
        <code>{"{{request.body.campo}}"}</code>, <code>{"{{request.params.id}}"}</code>,{" "}
        <code>{"{{request.query.nome}}"}</code>, <code>{"{{request.headers.nome}}"}</code>. Para textos, ponha aspas em
        volta.
      </p>
    </FormDialog>
  );
}

type ConfigDialogProps = { config: Config; onSave: (config: Config) => Promise<void>; onClose: () => void };

function ConfigDialog({ config, onSave, onClose }: ConfigDialogProps) {
  const [port, setPort] = useState(String(config.port));
  const [expose, setExpose] = useState(config.expose);
  const [publicUrl, setPublicUrl] = useState(config.publicUrl);
  const [notify, setNotify] = useState(config.notify);

  return (
    <FormDialog
      title="Configurar MockServer"
      onClose={onClose}
      onSubmit={() => onSave({ ...config, port: +port, expose, publicUrl: publicUrl.trim(), notify })}
    >
      <label className="field">
        Porta
        <input type="number" min={1} max={65535} required value={port} onChange={(e) => setPort(e.target.value)} />
      </label>
      <label className="check">
        <input type="checkbox" checked={expose} onChange={(e) => setExpose(e.target.checked)} />
        <span>
          Aceitar conexões de outras máquinas da rede
          <br />
          <span className="note">No Linux, os containers também precisam desta opção.</span>
        </span>
      </label>
      <label className="check">
        <input type="checkbox" checked={notify} onChange={(e) => setNotify(e.target.checked)} />
        <span>
          Notificar cada requisição
          <br />
          <span className="note">Só com o app escondido ou minimizado. Clique no aviso para abrir o MockServer.</span>
        </span>
      </label>
      <label className="field">
        URL de um túnel que você já usa, como o ngrok (opcional)
        <input
          type="url"
          placeholder="https://exemplo.ngrok.app"
          value={publicUrl}
          onChange={(e) => setPublicUrl(e.target.value)}
        />
      </label>
    </FormDialog>
  );
}

export const mock: Tool = {
  id: "mock",
  name: "MockServer",
  icon: "server",
  description: "Simular uma API e receber webhooks",
  group: "Serviços",
  keywords: ["webhook", "api", "servidor", "http", "túnel", "simular"],
  View,
};
