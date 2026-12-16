// Cron de 5 campos com números e `* , - /`, como o crontab. Sem segundos, nomes (MON) ou atalhos (@daily).

type Item = { from: number; to: number; step: number; star: boolean; single: boolean };

export type Field = {
  name: string;
  part: string;
  meaning: string;
  values: Set<number>;
  /** O campo começa com `*`: no dia do mês e no da semana, decide entre "e" e "ou". */
  star: boolean;
};

const MONTHS = ["", "janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
const DAYS = ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"];

const list = (items: string[]) => (items.length < 2 ? items.join("") : `${items.slice(0, -1).join(", ")} e ${items.at(-1)}`);

const SPECS = [
  {
    name: "Minuto", min: 0, max: 59, any: "qualquer minuto", unit: ["minuto", "minutos"],
    values: (v: string[]) => `${v.length > 1 ? "nos minutos" : "no minuto"} ${list(v)}`,
    range: (a: number, b: number) => `do minuto ${a} ao ${b}`,
  },
  {
    name: "Hora", min: 0, max: 23, any: "qualquer hora", unit: ["hora", "horas"],
    values: (v: string[]) => `às ${list(v.map((h) => `${h}h`))}`,
    range: (a: number, b: number) => `das ${a}h às ${b}h`,
  },
  {
    name: "Dia do mês", min: 1, max: 31, any: "qualquer dia", unit: ["dia", "dias"],
    values: (v: string[]) => `${v.length > 1 ? "nos dias" : "no dia"} ${list(v)}`,
    range: (a: number, b: number) => `do dia ${a} ao ${b}`,
  },
  {
    name: "Mês", min: 1, max: 12, any: "qualquer mês", unit: ["mês", "meses"],
    values: (v: string[]) => `em ${list(v.map((m) => MONTHS[+m]))}`,
    range: (a: number, b: number) => `de ${MONTHS[a]} a ${MONTHS[b]}`,
  },
  {
    // O 7 também é domingo, como no crontab.
    name: "Dia da semana", min: 0, max: 7, any: "qualquer dia da semana", unit: ["dia", "dias"],
    values: (v: string[]) => list(v.map((d) => DAYS[+d])),
    range: (a: number, b: number) => `de ${DAYS[a]} a ${DAYS[b]}`,
  },
];

type Spec = (typeof SPECS)[number];

function parseItem(text: string, spec: Spec): Item {
  const match = /^(\*|(\d+)(?:-(\d+))?)(?:\/(\d+))?$/.exec(text);
  if (!match) throw new Error(`${spec.name}: "${text}" não é válido. Use números com *, vírgula, hífen ou barra.`);
  const [, base, a, b, s] = match;
  const star = base === "*";
  const from = star ? spec.min : Number(a);
  // `5/15` vai do 5 até o fim, como no crontab.
  const to = star || (s && b === undefined) ? spec.max : Number(b ?? a);
  const step = Number(s ?? 1);
  for (const n of [from, to]) {
    if (n < spec.min || n > spec.max) throw new Error(`${spec.name}: ${n} está fora do intervalo de ${spec.min} a ${spec.max}.`);
  }
  if (from > to) throw new Error(`${spec.name}: o intervalo ${a}-${b} está invertido.`);
  if (step < 1) throw new Error(`${spec.name}: o passo precisa ser maior que zero.`);
  return { from, to, step, star, single: !star && s === undefined && from === to };
}

function describe(items: Item[], spec: Spec, part: string): string {
  if (part === "*") return spec.any;
  const singles = items.filter((i) => i.single).map((i) => String(i.from));
  const texts = items.flatMap((item) => {
    if (item.single) return [];
    if (item.step === 1) return [spec.range(item.from, item.to)];
    const every = `a cada ${item.step} ${spec.unit[1]}`;
    return [item.star ? every : `${every}, ${spec.range(item.from, item.to)}`];
  });
  return list([...(singles.length ? [spec.values(singles)] : []), ...texts]);
}

export function parseCron(expression: string): Field[] {
  const parts = expression.trim().split(/\s+/);
  if (parts.length !== 5) {
    throw new Error("Use 5 campos separados por espaço: minuto, hora, dia do mês, mês e dia da semana.");
  }
  return parts.map((part, index) => {
    const spec = SPECS[index];
    const items = part.split(",").map((text) => parseItem(text, spec));
    const values = new Set<number>();
    for (const { from, to, step } of items) {
      for (let n = from; n <= to; n += step) values.add(index === 4 ? n % 7 : n);
    }
    return { name: spec.name, part, meaning: describe(items, spec, part), values, star: part.startsWith("*") };
  });
}

const pad = (n: number) => String(n).padStart(2, "0");

/** Uma frase com a expressão inteira. */
export function describeCron(fields: Field[]): string {
  const [minute, hour, day, month, weekday] = fields;
  const plain = (f: Field) => /^\d+(,\d+)*$/.test(f.part);
  const parts: string[] = [];
  if (plain(minute) && plain(hour) && minute.values.size * hour.values.size <= 4) {
    parts.push(`às ${list([...hour.values].flatMap((h) => [...minute.values].map((m) => `${pad(h)}:${pad(m)}`)))}`);
  } else if (minute.part === "*") {
    parts.push("a cada minuto");
    if (hour.part !== "*") parts.push(hour.meaning);
  } else {
    parts.push(hour.part === "*" && !minute.part.includes("/") ? `${minute.meaning} de cada hora` : minute.meaning);
    if (hour.part !== "*") parts.push(hour.meaning);
  }
  // Como em nextRuns: se um dos campos começa com `*`, os dois precisam bater.
  if (day.part !== "*" && weekday.part !== "*") parts.push(`${day.meaning} ${day.star || weekday.star ? "e" : "ou"} ${weekday.meaning}`);
  else if (day.part !== "*") parts.push(day.meaning);
  else if (weekday.part !== "*") parts.push(weekday.meaning);
  if (month.part !== "*") parts.push(month.meaning);
  else if (day.part === "*" && weekday.part === "*" && hour.part !== "*") parts.push("todo dia");
  const text = parts.join(", ");
  return text[0].toUpperCase() + text.slice(1);
}

/** As próximas execuções no horário local, depois de `after`. Pode vir menos que `count` se a data não existe, como 30 de fevereiro. */
export function nextRuns(fields: Field[], after: Date, count: number): Date[] {
  const [minute, hour, day, month, weekday] = fields;
  // Como no crontab: com os dois campos de dia restritos, basta um deles bater.
  const dayMatches = (d: Date) =>
    day.star || weekday.star
      ? day.values.has(d.getDate()) && weekday.values.has(d.getDay())
      : day.values.has(d.getDate()) || weekday.values.has(d.getDay());
  const runs: Date[] = [];
  const d = new Date(after);
  d.setSeconds(0, 0);
  d.setMinutes(d.getMinutes() + 1);
  // O ciclo completo do calendário é de 28 anos; depois disso a data nunca acontece.
  const limit = new Date(d).setFullYear(d.getFullYear() + 28);
  while (runs.length < count && d.getTime() < limit) {
    if (!month.values.has(d.getMonth() + 1)) {
      d.setMonth(d.getMonth() + 1, 1);
      d.setHours(0, 0);
    } else if (!dayMatches(d)) {
      d.setDate(d.getDate() + 1);
      d.setHours(0, 0);
    } else if (!hour.values.has(d.getHours())) {
      d.setHours(d.getHours() + 1, 0);
    } else if (!minute.values.has(d.getMinutes())) {
      d.setMinutes(d.getMinutes() + 1);
    } else {
      runs.push(new Date(d));
      d.setMinutes(d.getMinutes() + 1);
    }
  }
  return runs;
}
