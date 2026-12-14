import assert from "node:assert/strict";
import { test } from "node:test";
import { upperSyntax } from "./sql-syntax.ts";

const check = (cases: [string, string][]) => {
  for (const [sql, expected] of cases) assert.equal(upperSyntax(sql), expected);
};

test("sobe palavras reservadas, funções e tipos", () => {
  check([
    [
      "select distinct c.nome, sum(p.total) as total from pedidos p left join clientes c on c.id = p.cliente_id where p.x is not null group by c.nome order by total desc nulls last limit 10 offset 5",
      "SELECT DISTINCT c.nome, SUM(p.total) AS total FROM pedidos p LEFT JOIN clientes c ON c.id = p.cliente_id WHERE p.x IS NOT NULL GROUP BY c.nome ORDER BY total DESC NULLS LAST LIMIT 10 OFFSET 5",
    ],
    [
      "select row_number() over (partition by a order by b rows between unbounded preceding and current row) from t",
      "SELECT ROW_NUMBER() OVER (PARTITION BY a ORDER BY b ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) FROM t",
    ],
    ["select top 10 * from t cross apply f(x)", "SELECT TOP 10 * FROM t CROSS APPLY f(x)"],
    ["offset 5 rows fetch next 10 rows only", "OFFSET 5 ROWS FETCH NEXT 10 ROWS ONLY"],
    ["insert into t (a) values (1) on conflict (a) do nothing", "INSERT INTO t (a) VALUES (1) ON CONFLICT (a) DO NOTHING"],
    ["now() - interval '1 day' at time zone 'utc'", "NOW() - INTERVAL '1 day' AT TIME ZONE 'utc'"],
    ["create or replace view v as select 1", "CREATE OR REPLACE VIEW v AS SELECT 1"],
    ["x::date, cast(coalesce(a, b) as text), y::int", "x::DATE, CAST(COALESCE(a, b) AS TEXT), y::INT"],
    [
      "create table t (id int primary key, date date not null, nome text, v varchar(10)); select nome text from t",
      "CREATE TABLE t (id INT PRIMARY KEY, date DATE NOT NULL, nome TEXT, v VARCHAR(10)); SELECT nome text FROM t",
    ],
    ["alter table t add column date date", "ALTER TABLE t ADD COLUMN date DATE"],
  ]);
});

test("não mexe em nomes que também são palavras do SQL", () => {
  check([
    ["status, type, key, password, date, day, count, p.order, uuid", "status, type, key, password, date, day, count, p.order, uuid"],
    ["select index, view from t where offset = 1", "SELECT index, view FROM t WHERE offset = 1"],
    ["select x as database, max(y) as date from t", "SELECT x AS database, MAX(y) AS date FROM t"],
    ["where a = :limit and b = @from and c = $1 and não_in = 1", "WHERE a = :limit AND b = @from AND c = $1 AND não_in = 1"],
    ["insert into rank (a) values (1)", "INSERT INTO rank (a) VALUES (1)"],
  ]);
});

test("não mexe em textos, identificadores entre aspas e comentários", () => {
  const sql = `'it''s from' "select" [order] \`group\` -- where\n/* join\nfrom */ $x$ select $x$ `;
  check([[`${sql}on`, `${sql}ON`]]);
});
