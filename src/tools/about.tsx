import { getVersion } from "@tauri-apps/api/app";
import { useEffect, useState } from "react";
import logo from "../../src-tauri/icon.svg";
import { ReleaseNotes, releases } from "../WhatsNew.tsx";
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
          <i>substantivo.</i> Latoeiro; produz e conserta artefatos metálicos trabalhando sobretudo com lata, folha de flandres e latão.
        </li>
	<li>
          <i>substantivo.</i> Remendão; mente aberta para fazer gambiarras com fita.
        </li>
        <li>
          <i>verbo.</i> Consertar o que não estava quebrado e, horas depois, consertar o conserto.
        </li>
      </ol>
      <figure>
        <img src={logo} alt="Logo do Tinker Tools: uma almotolia" width="64" height="64" />
        <figcaption>
          <b>O logo é uma almotolia</b>, a latinha de óleo do funileiro. Serve para tudo o que range ou emperra.
        </figcaption>
      </figure>
      <p className="note">Tinker Tools {version}. Tudo o que você cola aqui fica na sua máquina.</p>
      <h2 className="releases-title">Novidades</h2>
      <div className="releases">
        <ReleaseNotes list={releases} />
      </div>
    </article>
  );
}

export const about: Tool = {
  id: "about",
  name: "Sobre",
  description: "O que é um tinker?",
  keywords: ["whoami", "--whoami", "versão", "tinker", "about", "novidades", "changelog"],
  View,
};
