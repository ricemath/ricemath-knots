import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/knots.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
function outputBlock(document: string): string {
  const block = document.split(marker)[1]?.match(/^\s*```text\n([\s\S]*?)```/);
  assert.ok(block, "expected output block must follow the example marker");
  return block[1] ?? "";
}
function compareOutput(actual: string, expected: string): void {
  const actualLines = actual.split("\n");
  const expectedLines = expected.split("\n");
  assert.equal(actualLines.length, expectedLines.length, "example output line count");
  for (const [index, line] of expectedLines.entries()) {
    assert.equal(actualLines[index], line, `example output line ${String(index + 1)}`);
  }
}
await test("example output and source equal the document blocks", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const wasm = process.env.RICEMATH_KNOTS_WASM;
  assert.ok(wasm, "RICEMATH_KNOTS_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      new URL("../examples/example.ts", import.meta.url).pathname,
      wasm,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(result.stdout, outputBlock(document));
  const source = readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8");
  assert.equal(/```ts\n([\s\S]*?)```/.exec(document)?.[1], source, "example source block");
});
await test("a changed document output line fails with its line number", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const expected = outputBlock(document);
  const changed = document.replace(expected, expected.replace(/([^\n]+\n)([^\n]+)/, "$1changed"));
  assert.throws((): void => {
    compareOutput(expected, outputBlock(changed));
  }, /example output line 2/);
  assert.throws((): void => {
    compareOutput(expected, `${expected}\n`);
  }, /line count/);
});
await test("document covers all generated ids, required sections and manual steps", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`| \`KNOTS.${id}\` |`), `missing function table row ${id}`);
  }
  for (const section of [
    "Functions",
    "Errors",
    "Install",
    "Quick start",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), `missing section ${section}`);
  }
  assert.match(document, /by hand on your computer/i);
  assert.match(document, /office-addin-manifest validate/);
  assert.doesNotMatch(document, /TODO/);
  const readme = readFileSync(new URL("../../README.md", import.meta.url), "utf8");
  const languages = readme.split("\n").find((line) => line.startsWith("**Languages:**"));
  assert.ok(languages, "README must have a Languages line");
  assert.ok(readme.indexOf(languages) < readme.indexOf("## Install"));
  assert.equal(
    languages.split("[Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md)")
      .length - 1,
    1,
  );
});

await test("Given each function, When page examples replay, Then outputs match", async (): Promise<void> => {
  const document = readFileSync(documentUrl, "utf8");
  const path = process.env.RICEMATH_KNOTS_WASM;
  assert.ok(path);
  const knots = await load(readFileSync(path));
  setEngine(knots);
  const trefoil = knots.f64.braidClosure({ strands: 2, letters: [1, 1, 1] }).crossings;
  const hopf = knots.f64.braidClosure({ strands: 2, letters: [1, 1] }).crossings;
  const blocks = [
    ...document.matchAll(/```excel\n(=KNOTS\.([A-Z_]+)\((.*)\))\n```\s*```text\n([\s\S]*?)```/g),
  ];
  assert.equal(blocks.length, Object.keys(functions).length);
  const seen = new Set<string>();
  const started = performance.now();
  for (const block of blocks) {
    const [, formula, id, inputs, expected] = block;
    assert.ok(id && inputs && expected);
    const name = id.toLowerCase();
    assert.ok(!seen.has(name), `duplicate example ${name}`);
    seen.add(name);
    const body = document.split(`### ${name}\n`)[1]?.split("\n### ")[0];
    assert.ok(body, `missing section ${name}`);
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      assert.ok(body.includes(`**${label}:**`), `${name}: ${label}`);
    }
    const args = (inputs.match(/\{[^}]*\}|[^,]+/g) ?? []).map((arg): number | number[][] => {
      if (arg === "A1:D3") return trefoil.map((row): number[] => [...row]);
      if (arg === "A1:D2") return hopf.map((row): number[] => [...row]);
      if (arg.startsWith("{")) return [arg.slice(1, -1).split(",").map(Number)];
      assert.match(arg, /^\d+$/);
      return Number(arg);
    });
    const fn = (functions as Record<string, (...values: unknown[]) => unknown>)[name];
    assert.ok(fn, formula);
    const value = fn(...args);
    const cells = (Array.isArray(value) ? value.flat() : [value]) as (number | string | boolean)[];
    const actual = cells
      .map((cell): string => (typeof cell === "boolean" ? (cell ? "TRUE" : "FALSE") : String(cell)))
      .join("  ");
    compareOutput(`${actual}\n`, expected);
  }
  assert.ok(performance.now() - started < 60000, "page replay exceeds one minute");
});

await test("Given user pages, When the gate checks them, Then page policy passes", (): void => {
  for (const page of ["matlab", "excel"]) {
    const document = readFileSync(new URL(`../../docs/${page}.md`, import.meta.url), "utf8");
    assert.ok(document.trimEnd().endsWith("<!-- user-page -->"));
    assert.doesNotMatch(document, /\]\((?!https:\/\/|#)/);
  }
  const result = spawnSync("python3", ["-I", "tools/check_pages.py"], {
    encoding: "utf8",
    timeout: 10000,
    cwd: new URL("../../", import.meta.url),
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  const xll = readFileSync(new URL("../../docs/excel-xll.md", import.meta.url), "utf8");
  assert.ok(xll.includes("https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md"));
  assert.ok(xll.includes("justanyone.com"));
});
