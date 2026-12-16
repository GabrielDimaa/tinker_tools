import { about } from "./about.tsx";
import { base64 } from "./base64.tsx";
import { brazil } from "./brazil.tsx";
import { cron } from "./cron.tsx";
import { diff } from "./diff.tsx";
import { hash } from "./hash.tsx";
import { home } from "./home.tsx";
import { json } from "./json.tsx";
import { jwt } from "./jwt.tsx";
import { mock } from "./mock.tsx";
import { qr } from "./qr.tsx";
import { secrets } from "./secrets.tsx";
import { settings } from "./settings.tsx";
import { sql } from "./sql.tsx";
import { timestamp } from "./timestamp.tsx";
import type { Tool } from "./types.ts";
import { uuid } from "./uuid.tsx";
import { xml } from "./xml.tsx";

// Para criar uma ferramenta, basta incluí-la aqui: o menu e a palette leem esta lista. O app abre na primeira.
export const tools: Tool[] = [home, uuid, brazil, secrets, hash, qr, base64, timestamp, cron, jwt, json, xml, sql, diff, mock, settings, about];

export const groups = [...new Set(tools.flatMap((t) => t.group ?? []))];
export const footerTools = tools.filter((t) => t.footer);
