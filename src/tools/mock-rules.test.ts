import assert from "node:assert/strict";
import { test } from "node:test";
import { describeRule, headersToText, statusTone, textToHeaders } from "./mock-rules.ts";

test("headers vão e voltam, com dois-pontos no valor", () => {
  const headers: [string, string][] = [
    ["Location", "http://localhost:80/a"],
    ["X-Vazio", ""],
  ];
  assert.deepEqual(textToHeaders(headersToText(headers)), headers);
  assert.deepEqual(textToHeaders("\n A : b \n\nsem dois pontos"), [
    ["A", "b"],
    ["sem dois pontos", ""],
  ]);
});

test("cor do status", () => {
  assert.deepEqual(
    [200, 299, 302, 400, 503].map((s) => statusTone(s, true)),
    ["success", "success", "redirect", "failure", "failure"],
  );
  assert.equal(statusTone(404, false), "unmatched");
  assert.equal(statusTone(null, true), "pending");
});

test("descreve a sequência de respostas", () => {
  const reply = { headers: [], body: "" } as { headers: [string, string][]; body: string };
  const replies = [
    { ...reply, status: 500, delayMs: 0 },
    { ...reply, status: 200, delayMs: 1500 },
  ];
  assert.equal(describeRule({ id: "", method: "GET", path: "/", replies }), "Responde 500, depois 200 após 1,5 s");
});
