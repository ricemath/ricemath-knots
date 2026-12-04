import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { KnotsError, load, STATUS } from "../../wasm/js/knots.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  alexander_polynomial,
  arf_invariant,
  conway_polynomial,
  knot_determinant,
} from "../src/functions.ts";

await test("engine must be initialized", (): void => {
  assert.throws((): void => {
    engine();
  }, /engine/i);
});

await test("error mapping and injected Excel error factory", (): void => {
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  for (const [status, code] of [
    [STATUS.INVALID_INPUT, "#NUM!"],
    [STATUS.NO_VALUE, "#NUM!"],
    [256 + STATUS.INVALID_INPUT, "#NUM!"],
    [256 + STATUS.NO_VALUE, "#NUM!"],
    [STATUS.BAD_CALL, "#VALUE!"],
    [STATUS.PANIC, "#VALUE!"],
  ] as const) {
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new KnotsError(status, "test", "pd", "reason");
        }),
      new RegExp(`${code}.*pd`),
    );
  }
  const original = new Error("unrelated");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
});

await test("four functions over the wasm module and invalid ranges", async (): Promise<void> => {
  const wasmPath = process.env.RICEMATH_KNOTS_WASM;
  assert.ok(wasmPath, "RICEMATH_KNOTS_WASM must name the wasm module");
  const knots = await load(await readFile(wasmPath));
  setEngine(knots);

  for (const letters of [[], [1], [1, 1, 1], [-1, -1, -1], [1, -2, 1, -2]]) {
    const pd =
      letters.length === 0
        ? []
        : knots.f64.braidClosure({ strands: letters.includes(-2) ? 3 : 2, letters }).crossings;
    for (const [fn, member] of [
      [alexander_polynomial, knots.f64.alexanderPolynomial],
      [conway_polynomial, knots.f64.conwayPolynomial],
    ] as const) {
      const expected = member(pd);
      assert.deepEqual(fn(pd.map((row): number[] => [...row])), [
        [expected.low, expected.len, ...expected.coeffs.map(Number)],
      ]);
    }
    assert.equal(
      knot_determinant(pd.map((row): number[] => [...row])),
      Number(knots.f64.knotDeterminant(pd)),
    );
    assert.equal(arf_invariant(pd.map((row): number[] => [...row])), knots.f64.arfInvariant(pd));
  }
  for (const pd of [[[NaN, 1, 1, 1]], [[1.5, 1, 1, 1]], [[256, 1, 1, 1]], [[1, 1, 1]]]) {
    assert.throws((): unknown => alexander_polynomial(pd), /#NUM!.*pd/);
  }

  const wide = BigInt(Number.MAX_SAFE_INTEGER) + 2n;
  setEngine({ ...knots, f64: { ...knots.f64, knotDeterminant: (): bigint => wide } });
  assert.equal(knot_determinant([]), wide.toString());
  setEngine({
    ...knots,
    f64: {
      ...knots.f64,
      alexanderPolynomial: (): ReturnType<typeof knots.f64.alexanderPolynomial> => ({
        low: 0,
        len: 1,
        coeffs: [-wide],
      }),
    },
  });
  assert.deepEqual(alexander_polynomial([]), [[0, 1, (-wide).toString()]]);
  setEngine(knots);
  const link = knots.f64.braidClosure({ strands: 2, letters: [1, 1] }).crossings;
  assert.throws(
    (): unknown => knot_determinant(link.map((row): number[] => [...row])),
    /#NUM!.*pd/,
  );
});

await test("gate requires tools and rejects unexplained lint exceptions", async (): Promise<void> => {
  const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const helpers = gate.slice(gate.indexOf("fail()"), gate.indexOf("for tool in"));
  const block = gate.slice(
    gate.indexOf('step "Excel: functions.json'),
    gate.indexOf('step "Excel: manifest check"'),
  );
  const directory = mkdtempSync(join(tmpdir(), "knots-excel-"));
  try {
    mkdirSync(join(directory, "excel/src"), { recursive: true });
    const run = (missingTool = ""): ReturnType<typeof spawnSync> =>
      spawnSync(
        "bash",
        [
          "-c",
          'set -euo pipefail; step() { echo "$*"; }; ' +
            helpers +
            `
command() { if [ "$2" = "${missingTool}" ]; then return 1; fi; builtin command "$@"; }
tsc() { return 0; }; eslint() { return 0; }; prettier() { return 0; }
require_tool tsc; require_tool eslint
JS_TOOLS=unused
` +
            block +
            '\nprintf "GATE GREEN\\n"',
        ],
        { cwd: directory, encoding: "utf8" },
      );
    for (const tool of ["tsc", "eslint"]) {
      const missing = run(tool);
      assert.equal(missing.status, 1, String(missing.stderr));
      assert.match(String(missing.stderr), new RegExp(`required tool ${tool} is not installed`));
      assert.doesNotMatch(String(missing.stdout), /SKIPPED|GATE GREEN/);
    }
    const directive = ["eslint", "disable-next-line"].join("-");
    for (const comment of [
      `// ${directive}`,
      `// ${directive} some-rule`,
      `// ${directive} -- reason`,
    ]) {
      writeFileSync(join(directory, "excel/src/invalid.ts"), comment);
      const rejected = run();
      assert.notEqual(rejected.status, 0);
      assert.match(String(rejected.stderr), /excel\/src\/invalid.ts:1:/);
    }
    writeFileSync(join(directory, "excel/src/invalid.ts"), `// ${directive} some-rule -- reason`);
    assert.equal(run().status, 0);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
