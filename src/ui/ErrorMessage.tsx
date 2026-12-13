import type { ReactNode } from "react";
import { Icon } from "./Icon.tsx";

export function ErrorMessage({ children }: { children: ReactNode }) {
  return (
    <p role="alert" className="error">
      <Icon name="alert" />
      {children}
    </p>
  );
}
