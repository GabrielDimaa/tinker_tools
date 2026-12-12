import { useEffect, useState } from "react";

type Props = { text: string; label?: string; className?: string };

export function CopyButton({ text, label = "Copiar", className }: Props) {
  const [status, setStatus] = useState<string>();

  useEffect(() => {
    if (!status) return;
    const timer = setTimeout(() => setStatus(undefined), 1500);
    return () => clearTimeout(timer);
  }, [status]);

  const copy = () =>
    navigator.clipboard.writeText(text).then(
      () => setStatus("Copiado"),
      () => setStatus("Não foi possível copiar"),
    );

  return (
    <button type="button" className={className} disabled={!text} onClick={copy} aria-live="polite">
      {status ?? label}
    </button>
  );
}
