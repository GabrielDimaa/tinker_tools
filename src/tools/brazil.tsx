import { type ReactNode, useState } from "react";
import { CopyButton } from "../ui/CopyButton.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import { useCommand } from "../useCommand.ts";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import { Icon } from "../ui/Icon.tsx";
import type { Tool, ViewProps } from "./types.ts";

type Options = readonly (readonly [string, string])[];
type Doc = { id: string; name: string; keywords?: string[]; variants?: Options; byState?: true; needsState?: true; unmasked?: true; generateOnly?: true; command?: string; note?: string };

const DOCS: Doc[] = [
  { id: "cpf", name: "CPF" },
  {
    id: "cnpj",
    name: "CNPJ",
    keywords: ["alfanumérico"],
    variants: [
      ["numerico", "Numérico"],
      ["alfanumerico", "Alfanumérico"],
    ],
  },
  { id: "cnh", name: "CNH", keywords: ["habilitação", "carteira de motorista"], unmasked: true },
  { id: "renavam", name: "RENAVAM" },
  { id: "pis", name: "PIS", keywords: ["pasep", "nit"] },
  { id: "titulo", name: "Título de eleitor", byState: true },
  { id: "ie", name: "Inscrição estadual", keywords: ["ie", "sintegra"], byState: true, needsState: true },
  {
    id: "placa",
    name: "Placa",
    keywords: ["mercosul", "veículo"],
    variants: [
      ["mercosul", "Mercosul"],
      ["antiga", "Antiga"],
    ],
  },
  { id: "cep", name: "CEP", keywords: ["endereço"], byState: true },
  {
    id: "nfe",
    name: "Chave de NF-e",
    keywords: ["nfe", "nfce", "nota fiscal", "chave de acesso"],
    variants: [
      ["nfe", "NF-e"],
      ["nfce", "NFC-e"],
    ],
    byState: true,
  },
  {
    id: "cartao",
    name: "Cartão de teste",
    keywords: ["crédito", "luhn"],
    variants: [
      ["visa", "Visa"],
      ["mastercard", "Mastercard"],
      ["amex", "Amex"],
      ["elo", "Elo"],
      ["hipercard", "Hipercard"],
    ],
  },
  {
    id: "telefone",
    name: "Telefone",
    keywords: ["celular", "fixo", "ddd", "whatsapp"],
    variants: [
      ["celular", "Celular"],
      ["fixo", "Fixo"],
    ],
    byState: true,
    note: "Os números são sorteados e podem existir. Não envie mensagens para eles.",
  },
  {
    id: "email",
    name: "E-mail",
    keywords: ["email", "correio"],
    unmasked: true,
    generateOnly: true,
    command: "br_emails",
    note: "O domínio example.com é reservado para testes: nenhuma mensagem chega a alguém.",
  },
];

const PROFILES: Doc[] = [
  { id: "pessoa", name: "Pessoa completa", keywords: ["nome", "cadastro"] },
  { id: "empresa", name: "Empresa completa", keywords: ["razão social", "cadastro"] },
];

const ALL = [...DOCS, ...PROFILES];

const STATES = "AC AL AM AP BA CE DF ES GO MA MG MS MT PA PB PE PI PR RJ RN RO RR RS SC SE SP TO".split(" ");

const ACTIONS = [
  ["generate", "Gerar"],
  ["check", "Validar e formatar"],
] as const;

const MASKS = [
  ["masked", "Com pontuação"],
  ["raw", "Sem pontuação"],
] as const;

function View({ mode }: ViewProps) {
  const [action, setAction] = useState<(typeof ACTIONS)[number][0]>("generate");
  const doc = ALL.find((d) => d.id === mode)!;

  if (PROFILES.includes(doc)) return <Profile key={doc.id} id={doc.id} />;

  const controls = !doc.generateOnly && (
    <Segmented label="Ação" value={action} options={ACTIONS} onChange={setAction} />
  );
  // A chave limpa os resultados de um documento ao trocar para outro.
  return action === "generate" || doc.generateOnly ? (
    <Generate key={doc.id} doc={doc} controls={controls} />
  ) : (
    <Check key={doc.id} doc={doc} controls={controls} />
  );
}

type StateProps = { value: string; onChange: (uf: string) => void; required?: boolean };

function StatePicker({ value, onChange, required }: StateProps) {
  return (
    <label className="field">
      Estado
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        {!required && <option value="">Qualquer</option>}
        {STATES.map((uf) => (
          <option key={uf}>{uf}</option>
        ))}
      </select>
    </label>
  );
}

function Generate({ doc, controls }: { doc: Doc; controls: ReactNode }) {
  const [variant, setVariant] = useState(doc.variants?.[0][0] ?? "");
  const [uf, setUf] = useState(doc.needsState ? "SP" : "");
  const [mask, setMask] = useState<(typeof MASKS)[number][0]>("masked");
  const [count, setCount] = useState("10");
  const [run, setRun] = useState(0);
  const valid = /^\d{1,4}$/.test(count) && +count >= 1 && +count <= 1000;
  const { data = [], error } = useCommand<string[]>(
    doc.command ?? "br_generate",
    valid ? { doc: doc.id, uf, variant, masked: mask === "masked", count: +count } : null,
    run,
  );

  return (
    <>
      <form
        className="options"
        onSubmit={(e) => {
          e.preventDefault();
          setRun(run + 1);
        }}
      >
        {controls}
        {doc.variants && <Segmented label="Tipo" value={variant} options={doc.variants} onChange={setVariant} />}
        {doc.byState && <StatePicker value={uf} onChange={setUf} required={doc.needsState} />}
        {!doc.unmasked && <Segmented label="Formato" value={mask} options={MASKS} onChange={setMask} />}
        <label className="field">
          Quantidade
          <input
            type="number"
            min={1}
            max={1000}
            required
            value={count}
            onChange={(e) => setCount(e.target.value)}
          />
        </label>
        <button className="primary">Gerar</button>
      </form>
      {doc.note && <p className="note">{doc.note}</p>}
      {!valid || error ? (
        <ErrorMessage>
          {error ?? "A quantidade deve ficar entre 1 e 1000."}
        </ErrorMessage>
      ) : (
        <section className="results">
          <header>
            <span>{data.length === 1 ? "1 gerado" : `${data.length} gerados`}</span>
            <CopyButton text={data.join("\n")} label="Copiar todos" className="secondary" />
          </header>
          <ul>
            {data.map((value, i) => (
              <li key={i}>
                <code>{value}</code>
                <CopyButton text={value} />
              </li>
            ))}
          </ul>
        </section>
      )}
    </>
  );
}

type CheckResult = { valid: boolean; message: string; raw: string; masked: string };

function Check({ doc, controls }: { doc: Doc; controls: ReactNode }) {
  const [text, setText] = useState("");
  const [uf, setUf] = useState("");
  const { data } = useCommand<CheckResult>("br_check", text.trim() ? { doc: doc.id, uf, text } : null);

  return (
    <>
      <div className="options">
        {controls}
        {doc.needsState && <StatePicker value={uf} onChange={setUf} />}
      </div>
      <label className="field">
        Número, com ou sem pontuação
        <input
          type="text"
          value={text}
          onChange={(e) => setText(e.target.value)}
          spellCheck={false}
          autoComplete="off"
        />
      </label>
      <p role="status" className={data?.valid ? "valid" : "error"}>
        {data && <Icon name={data.valid ? "check" : "alert"} />}
        {data?.message}
      </p>
      {data && (
        <section className="results wide">
          <ul>
            {data.masked && !doc.unmasked && (
              <li>
                <span>Com pontuação</span>
                <code>{data.masked}</code>
                <CopyButton text={data.masked} />
              </li>
            )}
            <li>
              <span>Sem pontuação</span>
              <code>{data.raw}</code>
              <CopyButton text={data.raw} />
            </li>
          </ul>
        </section>
      )}
    </>
  );
}

function Profile({ id }: { id: string }) {
  const [uf, setUf] = useState("");
  const [run, setRun] = useState(0);
  const { data = [], error } = useCommand<[string, string][]>("br_profile", { company: id === "empresa", uf }, run);

  return (
    <>
      <form
        className="options"
        onSubmit={(e) => {
          e.preventDefault();
          setRun(run + 1);
        }}
      >
        <StatePicker value={uf} onChange={setUf} />
        <button className="primary">Gerar</button>
      </form>
      {error && (
        <ErrorMessage>
          {error}
        </ErrorMessage>
      )}
      <section className="results wide">
        <header>
          <span>Dados fictícios</span>
          <CopyButton
            text={data.length ? JSON.stringify(Object.fromEntries(data), null, 2) : ""}
            label="Copiar como JSON"
            className="secondary"
          />
        </header>
        <ul>
          {data.map(([name, value]) => (
            <li key={name}>
              <span>{name}</span>
              <code>{value}</code>
              <CopyButton text={value} />
            </li>
          ))}
        </ul>
      </section>
    </>
  );
}

export const brazil: Tool = {
  id: "brazil",
  name: "Dados brasileiros",
  icon: "idCard",
  description: "Gerar, validar e formatar documentos",
  group: "Gerar",
  keywords: ["documento", "4devs", "gerador", "validador", "teste"],
  actions: ALL.map(({ id, name, keywords }) => ({ mode: id, label: name, keywords })),
  submenu: true,
  View,
};
