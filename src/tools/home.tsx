import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { type Pull, type PullList, ago } from "../pulls-news.ts";
import { refreshPulls, usePulls } from "../pulls.ts";
import { CopyButton } from "../ui/CopyButton.tsx";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import { Icon } from "../ui/Icon.tsx";
import { Segmented } from "../ui/Segmented.tsx";
import { useCommand } from "../useCommand.ts";
import { type Journal, type Period, range, summarize, when } from "./journal.ts";
import type { Tool } from "./types.ts";

const PERIODS = [
  ["today", "Hoje"],
  ["yesterday", "Ontem"],
  ["week", "Semana"],
  ["year", "Ano"],
] as const;

function View() {
  // Voltar para a janela atualiza os commits e os tempos.
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const update = () => setNow(new Date());
    window.addEventListener("focus", update);
    return () => window.removeEventListener("focus", update);
  }, []);

  const { pulls, checkedAt, error, loading } = usePulls();
  const [openError, setOpenError] = useState<string>();
  const open = (command: string, args: Record<string, string>) => {
    setOpenError(undefined);
    invoke(command, args).catch((e) => setOpenError(String(e)));
  };

  const date = now.toLocaleDateString("pt-BR", { weekday: "long", day: "numeric", month: "long" });
  return (
    <>
      <div className="subtitle note">
        <p>{date[0].toUpperCase() + date.slice(1)}</p>
        <div>
          {checkedAt && (
            <span>Atualizado às {checkedAt.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" })}</span>
          )}
          <button className="secondary" disabled={loading} onClick={refreshPulls}>
            <Icon name="refresh" />
            {loading ? "Atualizando..." : "Atualizar"}
          </button>
        </div>
      </div>
      {(error ?? openError) && <ErrorMessage>{error ?? openError}</ErrorMessage>}
      {!pulls && !error && <p className="note">Buscando seus pull requests...</p>}
      {pulls && (
        <div className="pulls">
          <PullColumn
            title="Aguardando sua revisão"
            list={pulls.review}
            summary={(time) => `O mais antigo está aberto ${time}`}
            age={(p) => ago(p.createdAt, now)}
            onOpen={(url) => open("pulls_open", { url })}
          />
          <PullColumn
            title="Seus, sem revisão"
            list={pulls.mine}
            summary={(time) => `O mais parado está assim ${time}`}
            age={(p) => ago(p.updatedAt, now)}
            onOpen={(url) => open("pulls_open", { url })}
          />
        </div>
      )}
      <JournalSection now={now} onOpen={(repo, hash) => open("journal_open", { repo, hash })} />
    </>
  );
}

// Com mais do que isto, o Diário sairia da tela.
const SHORT_LIST = 4;

type PullColumnProps = {
  title: string;
  list: PullList;
  summary: (oldest: string) => string;
  age: (p: Pull) => string;
  onOpen: (url: string) => void;
};

function PullColumn({ title, list, summary, age, onOpen }: PullColumnProps) {
  const [expanded, setExpanded] = useState(false);
  const { items, total } = list;
  const hidden = items.length - SHORT_LIST;

  return (
    <section>
      <header>
        <strong>{total}</strong>
        <h2>{title}</h2>
        {/* O GitHub devolve os mais antigos primeiro. */}
        <p className="note">{items.length ? summary(age(items[0])) : "Nenhum."}</p>
      </header>
      <ul>
        {items.slice(0, expanded ? undefined : SHORT_LIST).map((p) => (
          <li key={p.url}>
            <button onClick={() => onOpen(p.url)} title="Abrir no navegador">
              <Icon name="pullRequest" />
              <span>
                {p.title}
                <small>
                  {p.repository.name} #{p.number}
                </small>
              </span>
              <small>{age(p)}</small>
              <Icon name="externalLink" />
            </button>
          </li>
        ))}
      </ul>
      {hidden > 0 && (
        <button className="link" aria-expanded={expanded} onClick={() => setExpanded(!expanded)}>
          <Icon name="chevronDown" />
          {expanded ? "Mostrar menos" : `Mostrar mais ${hidden}`}
        </button>
      )}
      {expanded && total > items.length && <p className="note">Mostrando os {items.length} mais antigos.</p>}
    </section>
  );
}

type JournalProps = { now: Date; onOpen: (repo: string, hash: string) => void };

function JournalSection({ now, onOpen }: JournalProps) {
  const [period, setPeriod] = useState<Period>("today");
  const args = range(period, now);
  const result = useCommand<Journal>("journal_read", args, now.getTime());
  // Ao trocar de período, os commits do anterior não podem aparecer com o título do novo.
  const { data, error } = result.args?.since === args.since ? result : {};
  const count = data?.repos.reduce((n, r) => n + r.commits.length, 0) ?? 0;

  return (
    <section className="journal">
      <header>
        <h2>Diário</h2>
        <Segmented label="Período" value={period} options={PERIODS} onChange={setPeriod} />
        <span role="status" className="note">
          {data && (count === 1 ? "1 commit" : `${count} commits`)}
        </span>
        <CopyButton
          label="Copiar resumo"
          className="secondary"
          text={data && count ? summarize(data.repos, period, now) : ""}
        />
      </header>
      {error && <ErrorMessage>{error}</ErrorMessage>}
      {!data && !error && <p className="note">Procurando seus repositórios...</p>}
      {data && count === 0 && (
        <p className="note">
          {data.scanned ? "Nenhum commit seu neste período." : "Nenhum repositório git encontrado."}
        </p>
      )}
      {data?.repos.map((repo) => (
        <section key={repo.path} title={repo.path}>
          <h3>
            <Icon name="folder" />
            {repo.name}
          </h3>
          <ul>
            {repo.commits.map(({ hash, time, subject, github }) => {
              const content = (
                <>
                  <code>{when(time, period)}</code>
                  <span>{subject}</span>
                </>
              );
              return (
                <li key={hash} title={github ? undefined : `${hash}\nSem link: não está no GitHub`}>
                  {github ? (
                    <button onClick={() => onOpen(github, hash)} title={`Abrir no navegador\n${hash}`}>
                      {content}
                      <Icon name="externalLink" />
                    </button>
                  ) : (
                    content
                  )}
                </li>
              );
            })}
          </ul>
        </section>
      ))}
      {data && data.warnings.length > 0 && (
        <details className="note">
          <summary>{data.warnings.length === 1 ? "1 aviso" : `${data.warnings.length} avisos`}</summary>
          {data.warnings.map((w) => (
            <p key={w}>{w}</p>
          ))}
        </details>
      )}
    </section>
  );
}

export const home: Tool = {
  id: "home",
  name: "Início",
  icon: "home",
  description: "Pull requests e diário de commits",
  keywords: ["home", "dashboard", "pr", "pull request", "github", "diário", "commits", "daily", "timesheet"],
  View,
};
