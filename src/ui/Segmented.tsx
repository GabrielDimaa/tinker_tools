import { useId } from "react";
import { Icon, type IconName } from "./Icon.tsx";

type Props<T extends string> = {
  label: string;
  value: T;
  /** Com ícone, o texto fica só para o leitor de tela e no `title`. */
  options: readonly (readonly [T, string, IconName?])[];
  onChange: (value: T) => void;
};

export function Segmented<T extends string>({ label, value, options, onChange }: Props<T>) {
  const name = useId();
  return (
    <fieldset className="segmented">
      <legend>{label}</legend>
      <div>
        {options.map(([id, text, icon]) => (
          <label key={id} title={icon && text}>
            <input type="radio" name={name} checked={id === value} onChange={() => onChange(id)} />
            {icon && <Icon name={icon} />}
            {icon ? <span>{text}</span> : text}
          </label>
        ))}
      </div>
    </fieldset>
  );
}
