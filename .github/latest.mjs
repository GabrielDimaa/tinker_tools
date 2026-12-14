// Monta o latest.json, que o app consulta para saber se há versão nova. Recebe a pasta com os arquivos .sig.
// Usa GH_REPO e TAG, os mesmos do workflow.
import { readFileSync, readdirSync } from "node:fs";
import { basename, join } from "node:path";

const { GH_REPO, TAG } = process.env;
const TARGETS = [
  [".exe", ["windows-x86_64-nsis"]],
  [".AppImage", ["linux-x86_64-appimage"]],
  [".deb", ["linux-x86_64-deb"]],
  [".app.tar.gz", ["darwin-x86_64-app", "darwin-aarch64-app"]],
];

const signatures = readdirSync(process.argv[2], { recursive: true }).filter((f) => f.endsWith(".sig"));
const platforms = {};
for (const [extension, targets] of TARGETS) {
  const found = signatures.filter((f) => f.endsWith(`${extension}.sig`));
  if (found.length !== 1) throw Error(`Esperava uma assinatura ${extension}, mas há ${found.length}.`);
  // O GitHub troca os espaços do nome por pontos.
  const file = basename(found[0], ".sig").replaceAll(" ", ".");
  const entry = {
    url: `https://github.com/${GH_REPO}/releases/download/${TAG}/${file}`,
    signature: readFileSync(join(process.argv[2], found[0]), "utf8"),
  };
  for (const target of targets) platforms[target] = entry;
}
console.log(JSON.stringify({ version: TAG.replace(/^v/, ""), platforms }, null, 2));
