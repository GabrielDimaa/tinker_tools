import { getVersion } from "@tauri-apps/api/app";
import { useEffect, useRef, useState } from "react";
import changelog from "../CHANGELOG.md?raw";
import { news, parse, type Release } from "./changelog.ts";

export const releases = parse(changelog);

const SEEN = "version";

export function ReleaseNotes({ list }: { list: Release[] }) {
  return list.map((r) => (
    <section key={r.version} className="release">
      <h3>
        {r.version} {r.date && <small>{r.date}</small>}
      </h3>
      <ul>
        {r.items.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    </section>
  ));
}

/** Depois de uma atualização, mostra uma vez as novidades das versões novas. */
export function WhatsNew() {
  const [found, setFound] = useState<{ version: string; list: Release[] }>();
  const dialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    if (import.meta.env.DEV) return;
    getVersion().then((version) => {
      const seen = localStorage.getItem(SEEN);
      localStorage.setItem(SEEN, version);
      // Sem versão guardada é a primeira instalação, ou uma vinda da 1.4.0, que ainda não guardava.
      const list = seen ? news(releases, seen, version) : [];
      if (list.length) setFound({ version, list });
    }, console.error);
  }, []);

  useEffect(() => {
    if (found) dialog.current?.showModal();
  }, [found]);

  if (!found) return null;
  return (
    <dialog ref={dialog} className="modal whats-new" aria-labelledby="whats-new-title">
      <form method="dialog">
        <h2 id="whats-new-title">Novidades da versão {found.version}</h2>
        {found.list.length === 1 ? (
          <ul>
            {found.list[0].items.map((item) => (
              <li key={item}>{item}</li>
            ))}
          </ul>
        ) : (
          <ReleaseNotes list={found.list} />
        )}
        <footer>
          <span className="space" />
          <button className="primary" autoFocus>
            Entendi
          </button>
        </footer>
      </form>
    </dialog>
  );
}
