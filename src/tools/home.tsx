import { invoke } from "@tauri-apps/api/core";
import { type ReactNode, useEffect, useState } from "react";
import { type Pull, type PullList, type Status, ago, groupMine, status, toReview } from "../pulls-news.ts";
import { refreshPulls, usePulls } from "../pulls.ts";
import { CopyButton } from "../ui/CopyButton.tsx";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import { Icon, type IconName } from "../ui/Icon.tsx";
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

  const mine = groupMine(pulls?.mine.items ?? []);
  const review = pulls && toReview(pulls);
  const oldest = review?.items[0];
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
            list={review ?? pulls.review}
            summary={oldest && `O mais antigo está aberto ${ago(oldest.createdAt, now)}`}
            age={(p) => ago(p.createdAt, now)}
            label={(p) => p.viewerLatestReview && MY_REVIEW[p.viewerLatestReview.state]}
            onOpen={(url) => open("pulls_open", { url })}
          />
          <PullColumn
            title="Seus pull requests"
            list={{ ...pulls.mine, items: mine.items }}
            merged={pulls.merged.items}
            summary={mine.summary}
            age={(p) => ago(p.mergedAt ?? p.updatedAt, now)}
            label={(p) => <StatusLabel {...STATUS[status(p)]} />}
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

const STATUS: Record<Status, StatusProps> = {
  changes: { text: "Mudanças pedidas", icon: "fileDiff" },
  approved: { text: "Aprovado", icon: "check" },
  waiting: { text: "Sem revisão" },
};

type StatusProps = { text: string; icon?: IconName };

const StatusLabel = ({ text, icon }: StatusProps) => (
  <b className={icon}>
    {icon && <Icon name={icon} />}
    {text}
  </b>
);

const MY_REVIEW: Record<string, ReactNode> = {
  APPROVED: <StatusLabel text="Você aprovou" icon="check" />,
  CHANGES_REQUESTED: <StatusLabel text="Você pediu mudanças" icon="fileDiff" />,
  COMMENTED: <StatusLabel text="Você comentou" />,
};

type PullColumnProps = {
  title: string;
  list: PullList;
  merged?: Pull[];
  summary?: string;
  age: (p: Pull) => string;
  label?: (p: Pull) => ReactNode;
  onOpen: (url: string) => void;
};

function PullColumn({ title, list, merged = [], summary, age, label, onOpen }: PullColumnProps) {
  const [expanded, setExpanded] = useState(false);
  const { items, total } = list;
  const hidden = items.length - SHORT_LIST;
  const row = (p: Pull) => {
    const tag = !p.mergedAt && label?.(p);
    return (
      <li key={p.url} className={p.mergedAt ? "merged" : undefined}>
        <button
          onClick={() => onOpen(p.url)}
          title={p.mergedAt ? "Merge feito hoje\nAbrir no navegador" : "Abrir no navegador"}
        >
          <Icon name={p.mergedAt ? "merge" : "pullRequest"} />
          <span>
            {p.title}
            <small>
              {p.repository.name} #{p.number}
              {tag && <> · {tag}</>} ·{" "}
              <b title="Linhas adicionadas e removidas">
                <ins>+{p.additions.toLocaleString("pt-BR")}</ins> <del>−{p.deletions.toLocaleString("pt-BR")}</del>
              </b>
            </small>
          </span>
          <small>{age(p)}</small>
          <Icon name="externalLink" />
        </button>
      </li>
    );
  };

  return (
    <section>
      <header>
        <strong>{total}</strong>
        <h2>{title}</h2>
        <p className="note">{summary || (merged.length ? "Nenhum aberto." : "Nenhum.")}</p>
      </header>
      <ul>{items.slice(0, expanded ? undefined : SHORT_LIST).map(row)}</ul>
      {hidden > 0 && (
        <button className="link" aria-expanded={expanded} onClick={() => setExpanded(!expanded)}>
          <Icon name="chevronDown" />
          {expanded ? "Mostrar menos" : `Mostrar mais ${hidden}`}
        </button>
      )}
      {expanded && total > items.length && <p className="note">Mostrando os {items.length} mais antigos.</p>}
      {merged.length > 0 && <ul>{merged.map(row)}</ul>}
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
