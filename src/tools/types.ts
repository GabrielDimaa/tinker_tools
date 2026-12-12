import type { ComponentType } from "react";

export type ViewProps = {
  /** Modo escolhido na palette ou na própria tela; indefinido até a primeira escolha. */
  mode?: string;
  setMode: (mode: string) => void;
  open: (toolId: string) => void;
};

export type Tool = {
  id: string;
  name: string;
  description: string;
  /** Sem grupo, aparece só na palette (ou no rodapé do menu, com `footer`). */
  group?: "Gerar" | "Converter";
  footer?: boolean;
  keywords: string[];
  /** Atalhos da palette que abrem a ferramenta já em um modo. */
  actions?: { mode: string; label: string; keywords?: string[] }[];
  View: ComponentType<ViewProps>;
};
