import { getVersion } from "@tauri-apps/api/app";
import { useEffect, useState } from "react";
import type { Tool } from "./types.ts";

function View() {
  const [version, setVersion] = useState("");
  useEffect(() => {
    getVersion().then(setVersion, console.error);
  }, []);

  return (
    <article className="about">
      <h2>
        tinker <small>/ˈtɪŋkə/</small>
      </h2>
      <ol>
        <li>
          <i>substantivo.</i> Funileiro ambulante; quem conserta panelas, tachos e o que mais aparecer.
        </li>
        <li>
          <i>verbo.</i> Fuçar em algo até funcionar, com mais curiosidade do que manual.
        </li>
        <li>
          <i>verbo.</i> Consertar o que não estava quebrado e, horas depois, consertar o conserto.
        </li>
        <li>
          <i>verbo.</i> Resolver um bug sem saber como e não encostar mais no arquivo, por respeito.
        </li>
        <li>
          <i>verbo.</i> Trocar uma linha "rapidinho" às 17h58 de uma sexta-feira.
        </li>
        <li>
          <i>verbo.</i> Automatizar em seis horas uma tarefa de cinco minutos que acontece uma vez por ano.
        </li>
        <li>
          <i>verbo.</i> Criar mais uma ferramenta porque as outras doze não eram bem assim. Ver: este app.
        </li>
      </ol>
      <p className="note">Tinker Tools {version}. Tudo o que você cola aqui fica na sua máquina.</p>
    </article>
  );
}

export const about: Tool = {
  id: "about",
  name: "Sobre",
  description: "O que é um tinker?",
  keywords: ["whoami", "--whoami", "versão", "tinker", "about"],
  View,
};
