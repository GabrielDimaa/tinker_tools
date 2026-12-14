import { useId } from "react";
import { Code } from "./Code.tsx";
import { CopyButton } from "./CopyButton.tsx";
import { ErrorMessage } from "./ErrorMessage.tsx";
import { Icon } from "./Icon.tsx";
import type { Language } from "./highlight.ts";

type InputProps = { label: string; value: string; onChange: (value: string) => void; placeholder?: string };

export function InputPane({ label, value, onChange, placeholder }: InputProps) {
  const id = useId();
  return (
    <section className="pane">
      <header>
        <label htmlFor={id}>{label}</label>
        <button disabled={!value} onClick={() => onChange("")}>
          <Icon name="trash" />
          Limpar
        </button>
      </header>
      <textarea
        id={id}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        spellCheck={false}
        autoComplete="off"
      />
    </section>
  );
}

type OutputProps = { label: string; value?: string; error?: string; language?: Language };

export function OutputPane({ label, value = "", error, language }: OutputProps) {
  return (
    <section className="pane" aria-label={label}>
      <header>
        <span>{label}</span>
        <CopyButton text={value} />
      </header>
      {error ? (
        <ErrorMessage>{error}</ErrorMessage>
      ) : (
        <pre tabIndex={0}>{language ? <Code text={value} language={language} /> : value}</pre>
      )}
    </section>
  );
}
