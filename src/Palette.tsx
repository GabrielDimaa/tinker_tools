import { Command } from "cmdk";
import { useState, type Ref } from "react";
import { score } from "./search.ts";
import { tools } from "./tools/index.ts";

type Props = { ref: Ref<HTMLDialogElement>; onSelect: (id: string, mode?: string) => void };

export function Palette({ ref, onSelect }: Props) {
  const [search, setSearch] = useState("");

  return (
    <dialog
      ref={ref}
      className="palette"
      aria-label="Buscar ferramenta"
      onClose={() => setSearch("")}
      onClick={(e) => e.target === e.currentTarget && e.currentTarget.close()}
    >
      <Command label="Buscar ferramenta" loop filter={(_, query, [label, ...rest] = []) => score(query, label, rest)}>
        <Command.Input
          value={search}
          onValueChange={setSearch}
          placeholder="Buscar ferramenta ou ação"
          spellCheck={false}
        />
        <Command.List>
          <Command.Empty>Nenhuma ferramenta encontrada.</Command.Empty>
          {tools.map((t) => (
            <Command.Item key={t.id} value={t.id} keywords={[t.name, ...t.keywords]} onSelect={() => onSelect(t.id)}>
              <b>{t.name}</b>
              <span>{t.description}</span>
            </Command.Item>
          ))}
          {search &&
            tools.flatMap((t) =>
              (t.actions ?? []).map((a) => (
                <Command.Item
                  key={`${t.id}:${a.mode}`}
                  value={`${t.id}:${a.mode}`}
                  keywords={[`${t.name} ${a.label}`, ...(a.keywords ?? [])]}
                  onSelect={() => onSelect(t.id, a.mode)}
                >
                  <b>{t.name}</b>
                  <span>{a.label}</span>
                </Command.Item>
              )),
            )}
        </Command.List>
      </Command>
      <p>
        <span>↑ ↓ navegar</span>
        <span>Enter abrir</span>
        <span>Esc fechar</span>
      </p>
    </dialog>
  );
}
