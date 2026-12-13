import type { ComponentType } from "react";
import type { IconName } from "../ui/Icon.tsx";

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
  /** Para as ferramentas que aparecem no menu. */
  icon?: IconName;
  /** Sem grupo, aparece só na palette (ou no rodapé do menu, com `footer`). */
  group?: "Gerar" | "Converter" | "Consultar" | "Serviços";
  footer?: boolean;
  keywords: string[];
  /** Atalhos da palette que abrem a ferramenta já em um modo. */
  actions?: { mode: string; label: string; keywords?: string[] }[];
  /** As ações viram itens do menu, e o nome da ação vira o título da tela. */
  submenu?: true;
  View: ComponentType<ViewProps>;
};
