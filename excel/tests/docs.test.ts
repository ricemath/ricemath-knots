import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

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
await test("document covers all generated ids, required sections and owner steps", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`| \`KNOTS.${id}\` |`), `missing function table row ${id}`);
  }
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), `missing section ${section}`);
  }
  assert.match(document, /owner steps/i);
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
