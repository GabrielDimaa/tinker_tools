import { about } from "./about.tsx";
import { base64 } from "./base64.tsx";
import { hash } from "./hash.tsx";
import { json } from "./json.tsx";
import { jwt } from "./jwt.tsx";
import { settings } from "./settings.tsx";
import { sql } from "./sql.tsx";
import type { Tool } from "./types.ts";
import { uuid } from "./uuid.tsx";

// Para criar uma ferramenta, basta incluí-la aqui: o menu e a palette leem esta lista.
export const tools: Tool[] = [uuid, hash, base64, jwt, json, sql, settings, about];

export const groups = [...new Set(tools.flatMap((t) => t.group ?? []))];
export const footerTools = tools.filter((t) => t.footer);
