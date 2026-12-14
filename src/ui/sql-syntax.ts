const any = (words: string) => `(?:${words.trim().split(/\s+/).join("|")})`;

const RESERVED = any(`
  ALL ALTER AND ANY AS ASC BEGIN BETWEEN BY CASCADE CASE CHECK COLLATE COMMIT CONSTRAINT CREATE CROSS CURRENT_DATE
  CURRENT_TIME CURRENT_TIMESTAMP CURRENT_USER DECLARE DEFAULT DELETE DESC DISTINCT DROP ELSE END EXCEPT EXEC EXECUTE
  EXISTS FALSE FETCH FOR FOREIGN FROM FULL GRANT GROUP HAVING ILIKE IN INNER INSERT INTERSECT INTO IS JOIN LATERAL LIKE
  LIMIT NATURAL NOT NULL ON OR ORDER OUTER OVER PRIMARY REFERENCES RETURNING REVOKE ROLLBACK SELECT SET SOME TABLE THEN
  TRUE TRUNCATE UNBOUNDED UNION UNIQUE UPDATE USING VALUES WHEN WHERE WITH`);

// Também servem de nome de coluna, então não contam onde caberia um nome: "SELECT index, view", "x AS offset", "view = 1".
const MAYBE = any(`
  ADD COLUMN CONFLICT DATABASE DO FUNCTION IF INDEX MATCHED MERGE NOTHING OFFSET PROCEDURE RECURSIVE RESTRICT RETURNS
  SCHEMA TEMP TEMPORARY TRANSACTION TRIGGER VIEW WINDOW`);
const NAME_BEFORE = String.raw`(?:[,(]\s*|\b(?:AS|SELECT|DISTINCT|BY|WHERE|AND|OR|SET)\s+)`;
const NAME_AFTER = String.raw`\s*(?:[,=<>.)]|\b(?:AS|IS|IN|LIKE|BETWEEN|ASC|DESC)\b)`;

// Só são sintaxe ao lado de certas palavras: "PRIMARY KEY" conta, uma coluna "key" não.
const IN_CONTEXT = [
  String.raw`(?:LEFT|RIGHT)(?=\s+(?:OUTER\s+)?JOIN\b)`,
  String.raw`TOP(?=\s*[\d(@])`,
  String.raw`PARTITION(?=\s+BY\b)`,
  String.raw`(?<=\b(?:PRIMARY|FOREIGN)\s+)KEY`,
  String.raw`(?<=\bOR\s+)REPLACE(?!\s*\()`,
  String.raw`(?<=\b(?:CROSS|OUTER)\s+)APPLY`,
  String.raw`NULLS(?=\s+(?:FIRST|LAST)\b)`,
  String.raw`(?<=\b(?:NULLS|FETCH)\s+)(?:FIRST|LAST|NEXT)`,
  String.raw`(?:ROWS|RANGE)(?=\s+(?:BETWEEN|UNBOUNDED|CURRENT|FETCH|ONLY|\d))`,
  String.raw`(?<=\d\s+)ROWS?`,
  String.raw`(?<=\bROWS?\s+)ONLY`,
  String.raw`CURRENT(?=\s+ROW\b)`,
  String.raw`(?<=\bCURRENT\s+)ROW`,
  String.raw`(?<=(?:\bUNBOUNDED|\d)\s+)(?:PRECEDING|FOLLOWING)`,
  String.raw`INTERVAL(?=\s*')`,
  String.raw`AT(?=\s+TIME\s+ZONE\b)`,
  String.raw`TIME(?=\s+ZONE\b)`,
  String.raw`(?<=\bTIME\s+)ZONE`,
].join("|");

const FUNCTIONS = any(`
  ABS AGE ARRAY_AGG AVG CAST CEIL CEILING CHARINDEX COALESCE CONCAT CONCAT_WS CONVERT COUNT DATEADD DATEDIFF DATENAME
  DATEPART DATE_PART DATE_TRUNC DAY DENSE_RANK EOMONTH EXTRACT FILTER FIRST_VALUE FLOOR FORMAT GENERATE_SERIES
  GEN_RANDOM_UUID GETDATE GREATEST GROUP_CONCAT IFNULL IIF ISNULL JSONB_AGG JSONB_BUILD_OBJECT JSON_AGG
  JSON_BUILD_OBJECT JSON_QUERY JSON_VALUE LAG LAST_VALUE LEAD LEAST LEFT LEN LENGTH LOWER LTRIM MAX MIN MOD MONTH NEWID
  NOW NTILE NULLIF NVL OPENJSON PERCENTILE_CONT POSITION POWER RANK REGEXP_REPLACE REPLACE RIGHT ROUND ROW_NUMBER RTRIM
  SPLIT_PART SQRT STRING_AGG STRING_SPLIT STUFF SUBSTR SUBSTRING SUM SYSDATETIME TO_CHAR TO_DATE TO_NUMBER TO_TIMESTAMP
  TRIM TRY_CAST TRY_CONVERT UNNEST UPPER YEAR`);

const TYPES = any(`
  BIGINT BIGSERIAL BOOLEAN BYTEA CHAR DATETIME DATETIME2 DATETIMEOFFSET DECIMAL INT INTEGER JSONB NCHAR NUMERIC NVARCHAR
  SERIAL SMALLINT TIMESTAMPTZ TINYINT UNIQUEIDENTIFIER VARBINARY VARCHAR`);
// "date" ou "text" costumam ser colunas: só são tipos depois de ::, em um CAST ou ao definir uma coluna.
const MAYBE_TYPES = any("BIT DATE FLOAT JSON MONEY REAL TEXT TIME TIMESTAMP UUID XML");
const CAST_BEFORE = String.raw`(?<=::\s*|\bCAST\s*\((?:[^()]|\([^()]*\))*\sAS\s+)`;
const COLUMN_BEFORE = String.raw`(?<=[\w"\]]\s+)(?<!\b(?:COLUMN|ADD|DROP|EXISTS|TABLE|ON|BY)\s+)`;

// Textos, identificadores entre aspas e comentários vêm antes, para as palavras dentro deles ficarem de fora.
// shortcut: aspas seguem o SQL padrão, não o escape com \ do MySQL; tratar ao incluir o dialeto MySQL.
const TOKEN = new RegExp(
  String.raw`'(?:[^']|'')*'|"[^"]*"|\`[^\`]*\`|\[[^\]]*\]|--[^\n]*|\/\*[\s\S]*?\*\/|(\$\w*\$)[\s\S]*?\1|(?<end>;)|` +
    // Nem parte de outra palavra, nem `tabela.coluna`, nem parâmetro (`@nome`, `$nome`, `:nome`).
    String.raw`(?=[a-z])(?<![\w.@#$À-ÿ])(?<!(?<!:):)(?:` +
    String.raw`(?<keyword>(?:${RESERVED}|${IN_CONTEXT}|(?<!${NAME_BEFORE})${MAYBE}(?!${NAME_AFTER}))\b)|` +
    String.raw`(?<builtin>(?<!\b(?:INTO|TABLE|REFERENCES)\s+)${FUNCTIONS}(?=\s*\()|(?:${TYPES}|${CAST_BEFORE}${MAYBE_TYPES})\b)|` +
    String.raw`(?<column>${COLUMN_BEFORE}${MAYBE_TYPES}\b)` +
    String.raw`)(?![À-ÿ$#])`,
  "gi",
);

type Word = { index: number; text: string; reserved: boolean };

/** Palavras da sintaxe SQL no texto: as reservadas, as funções comuns e os tipos. */
export function* sqlWords(sql: string): Generator<Word> {
  let defining = false; // dentro de um CREATE ou ALTER, onde "nome text" declara uma coluna
  for (const m of sql.matchAll(TOKEN)) {
    const { end, keyword, builtin, column } = m.groups!;
    if (end || /^select$/i.test(keyword)) defining = false;
    else if (/^(create|alter|declare)$/i.test(keyword)) defining = true;
    if (keyword || builtin || (column && defining)) yield { index: m.index, text: m[0], reserved: !!keyword };
  }
}

/** Deixa a sintaxe em maiúsculas, sem mexer em nomes, textos e comentários. */
export function upperSyntax(sql: string) {
  let out = "";
  let end = 0;
  for (const { index, text } of sqlWords(sql)) {
    out += sql.slice(end, index) + text.toUpperCase();
    end = index + text.length;
  }
  return out + sql.slice(end);
}
