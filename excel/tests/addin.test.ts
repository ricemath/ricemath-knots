import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const repository = new URL("../../", import.meta.url);
function sandbox(): string {
  const root = mkdtempSync(join(tmpdir(), "knots-addin-"));
  cpSync(new URL("excel", repository), join(root, "excel"), { recursive: true });
  return root;
}
function run(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(root, "excel/tools/addin.mjs"), ...args], {
    cwd: root,
    encoding: "utf8",
    timeout: 10000,
  });
}
function change(root: string, file: string, before: string, after: string): void {
  const path = join(root, "excel", file);
  writeFileSync(path, readFileSync(path, "utf8").replace(before, after));
}
await test("metadata is current and rejects changed or missing documentation", (): void => {
  const root = sandbox();
  assert.equal(run(root, "functions-json", "--check").status, 0);
  change(root, "src/functions.ts", "@param pd Dimensionless", "@param pd Changed dimensionless");
  const stale = run(root, "functions-json", "--check");
  assert.notEqual(stale.status, 0);
  assert.match(String(stale.stderr), /ALEXANDER_POLYNOMIAL.*line/);
  const path = join(root, "excel/src/functions.ts");
  writeFileSync(path, readFileSync(path, "utf8").replace(/@param pd [^\n]+/, "@param pd"));
  assert.match(String(run(root, "functions-json").stderr), /ALEXANDER_POLYNOMIAL.*param/);
  change(
    root,
    "src/functions.ts",
    "The symmetric Alexander polynomial in t, normalized at t = 1.",
    "",
  );
  assert.match(String(run(root, "functions-json").stderr), /ALEXANDER_POLYNOMIAL.*description/);
});
await test("manifest accepts the build resources and rejects invalid declarations", (): void => {
  for (const [before, after] of [
    ['DefaultValue="KNOTS"', 'DefaultValue="WRONG"'],
    ["/excel/src/register.js", "/missing.js"],
    ["<Version>0.1.0.0</Version>", "<Version>0.2.0.0</Version>"],
    ["</Hosts>", "</Broken>"],
    ['<?xml version="1.0" encoding="UTF-8"?>', '<?xml version="1.0"?><?xml version="1.0"?>'],
    ["<!-- Local HTTPS URLs are sideload placeholders. -->", "<!-- invalid -- comment -->"],
    ["<ProviderName>ricemath</ProviderName>", "<ProviderName>ricemath]]></ProviderName>"],
  ]) {
    assert.ok(before && after);
    const root = sandbox();
    assert.equal(run(root, "check-manifest").status, 0);
    change(root, "manifest.xml", before, after);
    assert.notEqual(run(root, "check-manifest").status, 0);
  }
});
await test("registration map contains exactly the 31 generated ids", (): void => {
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  const source = readFileSync(new URL("../src/register.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z_]+): functions\.([a-z_]+),$/gm)].map(
    (match): string => {
      assert.equal(match[1]?.toLowerCase(), match[2]);
      return match[1] ?? "";
    },
  );
  assert.equal(metadata.functions.length, 31);
  assert.deepEqual(ids.sort(), metadata.functions.map((fn): string => fn.id).sort());
});
await test("build preserves browser imports and writes every manifest resource", (): void => {
  if (spawnSync("tsc", ["--version"]).error) return;
  const root = sandbox();
  cpSync(new URL("wasm/js", repository), join(root, "wasm/js"), { recursive: true });
  const built = run(root, "build", join(root, "dist"));
  assert.equal(built.status, 0, String(built.stderr));
  assert.match(String(built.stdout), /SKIPPED: ricemath_knots_wasm.wasm/);
  for (const file of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
    "wasm/js/knots.js",
    "wasm/js/package.json",
    "excel/package.json",
  ])
    assert.ok(readFileSync(join(root, "dist", file)).length);
  assert.match(readFileSync(join(root, "dist/excel/src/register.js"), "utf8"), /\.\/engine\.js/);
  change(root, "manifest.xml", "/excel/src/register.js", "/missing.js");
  assert.notEqual(run(root, "build", join(root, "bad-dist")).status, 0);
});
