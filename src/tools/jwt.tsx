import { useEffect, useState } from "react";
import { InputPane, OutputPane } from "../ui/Panes.tsx";
import { useCommand } from "../useCommand.ts";
import { describeTime } from "./jwt-time.ts";
import { ErrorMessage } from "../ui/ErrorMessage.tsx";
import type { Tool } from "./types.ts";

type Jwt = Record<"header" | "payload", string> &
  Record<"iat" | "nbf" | "exp", number | null> & { alg: string | null };

function View() {
  const [token, setToken] = useState("");
  const { data, error } = useCommand<Jwt>("jwt_decode", token.trim() ? { token } : null);
  const [now, setNow] = useState(Date.now);

  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, []);

  const expired = data?.exp != null && data.exp * 1000 <= now;
  const early = data?.nbf != null && data.nbf * 1000 > now;

  return (
    <>
      <InputPane label="Token" value={token} onChange={setToken} placeholder="eyJhbGciOi..." />
      {error && (
        <ErrorMessage>
          {error}
        </ErrorMessage>
      )}
      {data && (
        <>
          <dl className="facts">
            <div>
              <dt>Situação</dt>
              <dd className={expired || early ? "error" : undefined}>
                {expired ? "Expirado" : early ? "Ainda não é válido" : data.exp == null ? "Sem expiração" : "No prazo"}
              </dd>
            </div>
            {data.exp != null && <Fact name="Expira" value={describeTime(data.exp, now)} />}
            {data.nbf != null && <Fact name="Válido a partir de" value={describeTime(data.nbf, now)} />}
            {data.iat != null && <Fact name="Emitido" value={describeTime(data.iat, now)} />}
            <Fact name="Algoritmo" value={data.alg ?? "não informado"} />
            <Fact name="Assinatura" value="não verificada" />
          </dl>
          <div className="panes">
            <OutputPane label="Header" value={data.header} language="json" />
            <OutputPane label="Payload" value={data.payload} language="json" />
          </div>
        </>
      )}
    </>
  );
}

const Fact = ({ name, value }: { name: string; value: string }) => (
  <div>
    <dt>{name}</dt>
    <dd>{value}</dd>
  </div>
);

export const jwt: Tool = {
  id: "jwt",
  name: "JWT",
  icon: "key",
  description: "Decodificar header, payload e expiração",
  group: "Converter",
  keywords: ["token", "bearer", "decode", "decodificar"],
  View,
};
