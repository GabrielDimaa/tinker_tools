import { useEffect, useState } from "react";
import { Icon } from "./Icon.tsx";

type Props = { text: string; label?: string; className?: string };

export function CopyButton({ text, label = "Copiar", className }: Props) {
  const [status, setStatus] = useState<"done" | "failed">();

  useEffect(() => {
    if (!status) return;
    const timer = setTimeout(() => setStatus(undefined), 1500);
    return () => clearTimeout(timer);
  }, [status]);

  const copy = () =>
    navigator.clipboard.writeText(text).then(
      () => setStatus("done"),
      () => setStatus("failed"),
    );

  const caption = status === "done" ? "Copiado" : status === "failed" ? "Não foi possível copiar" : label;
  return (
    <button type="button" className={className} disabled={!text} onClick={copy} aria-live="polite" title={caption}>
      <Icon name={status === "done" ? "check" : status === "failed" ? "alert" : "copy"} />
      <span className={status === "failed" ? undefined : "copy-label"}>{caption}</span>
    </button>
  );
}
