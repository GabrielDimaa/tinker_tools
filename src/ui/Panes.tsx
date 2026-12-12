import { useId } from "react";
import { CopyButton } from "./CopyButton.tsx";

type InputProps = { label: string; value: string; onChange: (value: string) => void; placeholder?: string };

export function InputPane({ label, value, onChange, placeholder }: InputProps) {
  const id = useId();
  return (
    <section className="pane">
      <header>
        <label htmlFor={id}>{label}</label>
        <button disabled={!value} onClick={() => onChange("")}>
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

type OutputProps = { label: string; value?: string; error?: string };

export function OutputPane({ label, value = "", error }: OutputProps) {
  return (
    <section className="pane" aria-label={label}>
      <header>
        <span>{label}</span>
        <CopyButton text={value} />
      </header>
      {error ? (
        <p role="alert" className="error">
          {error}
        </p>
      ) : (
        <pre tabIndex={0}>{value}</pre>
      )}
    </section>
  );
}
