import { useMemo } from "react";
import { type Language, highlight } from "./highlight.ts";

/** Texto de um resultado, com as cores da linguagem. */
export function Code({ text, language }: { text: string; language: Language }) {
  return useMemo(
    () =>
      highlight(text, language).map(({ text, kind }, i) =>
        kind ? (
          <span key={i} className={`code-${kind}`}>
            {text}
          </span>
        ) : (
          text
        ),
      ),
    [text, language],
  );
}
