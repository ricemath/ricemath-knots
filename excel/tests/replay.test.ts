import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/knots.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { argumentsOf, expected, fixtures } from "./lib/fixtures.ts";

type Binding = (...args: (number | number[][])[]) => unknown;
const bindings = functions as unknown as Record<string, Binding>;
await test("every wrapper member has exactly one documented custom function", async (): Promise<void> => {
  const declarations = await readFile(new URL("../../wasm/js/knots.d.ts", import.meta.url), "utf8");
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/@customfunction (\w+)/g)].map(
    (match): string | undefined => match[1],
  );
  for (const match of declarations.matchAll(/^  (\w+)\(/gm)) {
    const member = match[1] ?? "";
    if (member === "call" || member === "constructor") continue;
    const name = member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
    assert.equal(typeof bindings[name], "function", `missing custom function for ${member}`);
    assert.equal(ids.filter((id): boolean => id === name.toUpperCase()).length, 1, member);
  }
});
await test("every native R line replays with equal bits or the mapped Excel error", async (): Promise<void> => {
  const path = process.env.RICEMATH_KNOTS_RESULTS;
  assert.ok(path, "RICEMATH_KNOTS_RESULTS must name the native results file");
  const wasm = process.env.RICEMATH_KNOTS_WASM;
  assert.ok(wasm, "RICEMATH_KNOTS_WASM must name the wasm module");
  const knots = await load(await readFile(wasm));
  for (const member of Object.keys(knots.f64)) {
    if (member === "call") continue;
    const name = member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
    assert.equal(typeof bindings[name], "function", `missing custom function for ${member}`);
  }
  setEngine(knots);
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const rows = await fixtures();
  let replayed = 0,
    unbound = 0;
  const seen = new Set<string>();
  const content = await readFile(path, "utf8");
  for (const line of content.trim().split("\n")) {
    const [tag, file = "", id = "", caseName = "", , result = "-", status = ""] = line.split("\t");
    if (tag !== "R") continue;
    const name = knots.functionNames[Number(id)] ?? "";
    const fn = bindings[name];
    if (!fn) {
      unbound++;
      continue;
    }
    const key = `${file}:${name}:${caseName}`;
    const row = rows.get(key);
    assert.ok(row, key);
    assert.ok(!seen.has(key), `duplicate ${key}`);
    seen.add(key);
    const input = argumentsOf(row);
    if (Number(status) !== 0) {
      const kind = Number(status) % 256;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): unknown => fn(...input),
        (error: unknown): boolean => error instanceof Error && error.message.startsWith(code),
        key,
      );
    } else assert.deepEqual(fn(...input), expected(name, result), key);
    replayed++;
  }
  console.log(`Excel replay: ${String(replayed)} R lines; ${String(unbound)} unbound lines`);
  assert.equal(unbound, 0, "every wrapper function must be bound");
  assert.ok(replayed > 0);
  assert.equal(replayed, Number(/END\s+(\d+)$/.exec(content.trim())?.[1]));
  for (const [key, row] of rows) {
    if (row[5] !== "InvalidInput:out") assert.ok(seen.has(key), `missing R line ${key}`);
  }
});
