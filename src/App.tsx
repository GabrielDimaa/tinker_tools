import { useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { Palette } from "./Palette.tsx";
import { footerTools, groups, tools } from "./tools/index.ts";

export function App() {
  const [current, setCurrent] = useState<{ id: string; mode?: string }>({ id: tools[0].id });
  const palette = useRef<HTMLDialogElement>(null);
  const main = useRef<HTMLElement>(null);

  const openPalette = () => {
    const dialog = palette.current;
    if (!dialog || dialog.open) return;
    dialog.showModal();
    // Sem isto, o foco para no contêiner do cmdk, que também é focável.
    dialog.querySelector("input")?.focus();
  };

  useEffect(() => {
    openPalette();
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

  const navItem = (id: string, name: string) => (
    <button key={id} aria-current={id === tool.id ? "page" : undefined} onClick={() => setCurrent({ id })}>
      {name}
    </button>
  );

  return (
    <div className="app">
      <nav aria-label="Ferramentas">
        <strong>Tinker Tools</strong>
        <button className="search" onClick={openPalette}>
          Buscar ferramenta <kbd>Ctrl K</kbd>
        </button>
        {groups.map((group) => (
          <section key={group}>
            <h2>{group}</h2>
            {tools.filter((t) => t.group === group).map((t) => navItem(t.id, t.name))}
          </section>
        ))}
        <footer>{footerTools.map((t) => navItem(t.id, t.name))}</footer>
      </nav>
      <main ref={main}>
        <h1>{tool.name}</h1>
        <tool.View
          key={tool.id}
          mode={current.mode}
          setMode={(mode) => setCurrent({ id: tool.id, mode })}
          open={(id) => setCurrent({ id })}
        />
      </main>
      <Palette ref={palette} onSelect={openFromPalette} />
    </div>
  );
}
