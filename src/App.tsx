import { useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { listen } from "@tauri-apps/api/event";
import { Palette } from "./Palette.tsx";
import { UpdateBanner } from "./UpdateBanner.tsx";
import { WhatsNew } from "./WhatsNew.tsx";
import { watchPulls } from "./pulls.ts";
import { footerTools, groups, tools } from "./tools/index.ts";
import { Icon } from "./ui/Icon.tsx";
import type { Tool } from "./tools/types.ts";

export function App() {
  const [current, setCurrent] = useState<{ id: string; mode?: string }>({ id: tools[0].id });
  const [expanded, setExpanded] = useState(false);
  const palette = useRef<HTMLDialogElement>(null);
  const main = useRef<HTMLElement>(null);

  const openPalette = () => {
    const dialog = palette.current;
    if (!dialog || dialog.open) return;
    dialog.showModal();
    // Sem isto, o foco para no contêiner do cmdk, que também é focável.
    dialog.querySelector("input")?.focus();
  };

  useEffect(watchPulls, []);

  // O clique no aviso do MockServer abre a tela dele.
  useEffect(() => {
    const off = listen<string>("open-tool", (e) => {
      palette.current?.close();
      setCurrent({ id: e.payload });
    });
    return () => void off.then((f) => f());
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "k") {
        e.preventDefault();
        if (palette.current?.open) palette.current.close();
        else openPalette();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  // Pela palette, o foco vai direto para o campo principal da ferramenta.
  const openFromPalette = (id: string, mode?: string) => {
    flushSync(() => setCurrent((c) => ({ id, mode: mode ?? (c.id === id ? c.mode : undefined) })));
    palette.current?.close();
    const find = (selector: string) => main.current?.querySelector<HTMLElement>(selector);
    (find("textarea") ?? find("input:checked"))?.focus();
  };

  const tool = tools.find((t) => t.id === current.id)!;
  const mode = current.mode ?? (tool.submenu && tool.actions?.[0].mode);
  const title = (tool.submenu && tool.actions?.find((a) => a.mode === mode)?.label) || tool.name;

  // Abrir um item pela palette mostra onde ele fica no menu.
  useEffect(() => {
    if (tool.submenu) setExpanded(true);
    // Espera o submenu abrir.
    requestAnimationFrame(() =>
      document.querySelector("nav [aria-current]")?.scrollIntoView({ block: "nearest" }),
    );
  }, [tool, mode]);

  const navItem = ({ id, icon }: Pick<Tool, "id" | "icon">, name: string, itemMode?: string) => (
    <button
      key={itemMode ?? id}
      aria-current={id === tool.id && (!itemMode || itemMode === mode) ? "page" : undefined}
      onClick={() => setCurrent({ id, mode: itemMode })}
    >
      {icon && <Icon name={icon} />}
      {name}
    </button>
  );

  const submenu = (t: Tool) => (
    <details key={t.id} open={expanded} onToggle={(e) => setExpanded(e.currentTarget.open)}>
      <summary>
        {t.icon && <Icon name={t.icon} />}
        {t.name}
      </summary>
      {t.actions?.map((a) => navItem({ id: t.id }, a.label, a.mode))}
    </details>
  );

  return (
    <div className="app">
      <UpdateBanner />
      <WhatsNew />
      <nav aria-label="Ferramentas">
        <strong>Tinker Tools</strong>
        <button className="search" onClick={openPalette}>
          <Icon name="search" />
          Buscar ferramenta <kbd>Ctrl K</kbd>
        </button>
        <div className="groups">
          <section>{navItem(tools[0], tools[0].name)}</section>
          {groups.map((group) => (
            <section key={group}>
              <h2>{group}</h2>
              {tools.filter((t) => t.group === group).map((t) => (t.submenu ? submenu(t) : navItem(t, t.name)))}
            </section>
          ))}
        </div>
        <footer>{footerTools.map((t) => navItem(t, t.name))}</footer>
      </nav>
      <main ref={main}>
        <h1>{title}</h1>
        <tool.View
          key={tool.id}
          mode={mode}
          setMode={(mode) => setCurrent({ id: tool.id, mode })}
          open={(id) => setCurrent({ id })}
        />
      </main>
      <Palette ref={palette} onSelect={openFromPalette} />
    </div>
  );
}
