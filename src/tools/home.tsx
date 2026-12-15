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
import {
  type Entry,
  type Page,
  type Progress,
  type PullStatus,
  STATUS_TEXT,
  entries,
  loadAll,
  summarizePulls,
} from "./pull-history.ts";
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
      <JournalSection
        now={now}
        onOpen={(repo, hash) => open("journal_open", { repo, hash })}
        onOpenPull={(url) => open("pulls_open", { url })}
      />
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

type JournalProps = { now: Date; onOpen: (repo: string, hash: string) => void; onOpenPull: (url: string) => void };

const VIEWS = [
  ["commits", "Commits"],
  ["pulls", "Pull requests"],
] as const;

const STATUS_ICON: Record<PullStatus, IconName> = {
  open: "pullRequest",
  approved: "pullRequest",
  changes: "fileDiff",
  merged: "merge",
  closed: "pullRequest",
};

const PullStatusIcon = ({ status }: { status: PullStatus }) => (
  <span className={`pull-status ${status}`} role="img" aria-label={STATUS_TEXT[status]} title={STATUS_TEXT[status]}>
    <Icon name={STATUS_ICON[status]} />
    {status === "approved" && <Icon name="check" />}
  </span>
);

const count = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

function JournalSection({ now, onOpen, onOpenPull }: JournalProps) {
  const [view, setView] = useState<(typeof VIEWS)[number][0]>("commits");
  const [period, setPeriod] = useState<Period>("today");
  const args = range(period, now);
  const result = useCommand<Journal>("journal_read", args, now.getTime());
  const iso = { since: new Date(args.since * 1000).toISOString(), until: new Date(args.until * 1000).toISOString() };
  // O ano leva dezenas de segundos para carregar: só volta a buscar ao trocar de período.
  const pulls = usePullHistory(view === "pulls" ? iso : null, period === "year" ? 0 : now.getTime());
  // Ao trocar de período, os dados do anterior não podem aparecer com o título do novo.
  const { data, error } = result.args?.since === args.since ? result : {};
  const { opened, reviewed } = pulls;
  const history = opened && reviewed && entries({ opened, reviewed }, args.since, args.until);
  const loading = !opened?.done || !reviewed?.done;
  const truncated = !loading && [opened, reviewed].some((l) => l && l.items.length < l.total);
  const commits = data?.repos.reduce((n, r) => n + r.commits.length, 0) ?? 0;

  return (
    <section className="journal">
      <header>
        <h2>Diário</h2>
        <Segmented label="Mostrar" value={view} options={VIEWS} onChange={setView} />
        <Segmented label="Período" value={period} options={PERIODS} onChange={setPeriod} />
        <span role="status" className="note">
          {view === "commits"
            ? data && count(commits, "commit", "commits")
            : opened && reviewed && loading
              ? `${pulls.error ? "Parou em" : "Carregando"} ${opened.items.length + reviewed.items.length} de ${opened.total + reviewed.total}${pulls.error ? "" : "..."}`
              : history &&
                `${count(history.opened.length, "aberto", "abertos")} · ${count(history.reviewed.length, "revisado", "revisados")}`}
        </span>
        <CopyButton
          label="Copiar resumo"
          className="secondary"
          text={
            view === "commits"
              ? data && commits
                ? summarize(data.repos, period, now)
                : ""
              : history && !loading && (history.opened.length || history.reviewed.length)
                ? summarizePulls(history.opened, history.reviewed, period, now)
                : ""
          }
        />
      </header>
      {view === "pulls" ? (
        <PullHistory
          history={history}
          loading={loading}
          truncated={truncated}
          error={pulls.error}
          period={period}
          onOpen={onOpenPull}
        />
      ) : (
        <CommitList data={data} error={error} period={period} onOpen={onOpen} />
      )}
    </section>
  );
}

type Loaded = { key?: string; opened?: Progress; reviewed?: Progress; error?: string };

/**
 * Carrega as duas listas em paralelo, 30 por vez, e mostra cada página assim que chega: buscar tudo de uma vez passa do tempo limite do GitHub.
 * Volta a buscar quando o período muda, quando a lista é aberta de novo ou quando `refresh` muda.
 */
function usePullHistory(args: { since: string; until: string } | null, refresh: number): Loaded {
  const [state, setState] = useState<Loaded>({});
  const key = JSON.stringify(args);

  useEffect(() => {
    const current: typeof args = JSON.parse(key);
    if (!current) return;
    let stopped = false;
    // No mesmo período, a lista antiga fica na tela até a nova chegar inteira.
    setState((s) => (s.key === key ? { ...s, error: undefined } : { key }));
    for (const kind of ["opened", "reviewed"] as const) {
      loadAll(
        (after) => invoke<Page>("pulls_history", { kind, ...current, after }),
        (progress) => setState((s) => (progress.done || !s[kind]?.done ? { ...s, [kind]: progress } : s)),
        () => stopped,
      ).catch((e) => stopped || setState((s) => ({ ...s, error: String(e) })));
    }
    return () => {
      stopped = true;
    };
  }, [key, refresh]);

  return state.key === key ? state : {};
}

type PullHistoryProps = {
  history?: ReturnType<typeof entries>;
  loading: boolean;
  truncated: boolean;
  error?: string;
  period: Period;
  onOpen: (url: string) => void;
};

function PullHistory({ history, loading, truncated, error, period, onOpen }: PullHistoryProps) {
  // Com erro no meio da busca, o que já chegou continua na tela.
  const failure = error && <ErrorMessage>{error} Troque o período para tentar de novo.</ErrorMessage>;
  if (!history) return failure || <p className="note">Buscando seus pull requests...</p>;
  const groups: [string, Entry[]][] = [
    ["Abertos por você", history.opened],
    ["Revisados por você", history.reviewed],
  ];
  return (
    <>
      {failure}
      {!loading && !history.opened.length && !history.reviewed.length && (
        <p className="note">Nenhum pull request seu neste período.</p>
      )}
      {groups.map(
        ([title, list]) =>
          list.length > 0 && (
            <section key={title}>
              <h3>{title}</h3>
              <ul>
                {list.map(({ pull, time, status }) => (
                  <li key={pull.url}>
                    <button onClick={() => onOpen(pull.url)} title="Abrir no navegador">
                      <code>{when(time, period)}</code>
                      <PullStatusIcon status={status} />
                      <span>
                        {pull.title}
                        <small>
                          {pull.repository.name} #{pull.number}
                        </small>
                      </span>
                      <Icon name="externalLink" />
                    </button>
                  </li>
                ))}
              </ul>
            </section>
          ),
      )}
      {truncated && <p className="note">O GitHub devolve até 1000 pull requests por busca. Os mais antigos ficaram de fora.</p>}
    </>
  );
}

type CommitListProps = { data?: Journal; error?: string; period: Period; onOpen: (repo: string, hash: string) => void };

function CommitList({ data, error, period, onOpen }: CommitListProps) {
  const commits = data?.repos.reduce((n, r) => n + r.commits.length, 0) ?? 0;
  return (
    <>
      {error && <ErrorMessage>{error}</ErrorMessage>}
      {!data && !error && <p className="note">Procurando seus repositórios...</p>}
      {data && commits === 0 && (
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
    </>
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
