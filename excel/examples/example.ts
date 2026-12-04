import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/knots.js";
import { call, setEngine } from "../src/engine.ts";
import {
  exponent_sum,
  fox_coloring_count,
  jones_polynomial,
  knot_determinant,
  seifert_circle_count,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts module.wasm");
const knots = await load(readFileSync(path));
setEngine(knots);
const pd = knots.f64
  .braidClosure({ strands: 2, letters: [1, 1, 1] })
  .crossings.map((row): number[] => [...row]);

function cell(value: number | string | boolean): string {
  if (typeof value === "number") return String(Number(value.toPrecision(12)));
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  return value;
}
function row(formula: string, evaluate: () => unknown): void {
  try {
    const value = evaluate();
    const cells = (Array.isArray(value) ? value.flat() : [value]) as (number | string | boolean)[];
    console.log(`${formula} | ${cells.map(cell).join("  ")}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
console.log("A1:D3 (crossing labels):");
for (const crossing of pd) console.log(crossing.map(cell).join("  "));
console.log("Formula | Cell(s)");
row("=KNOTS.EXPONENT_SUM({2,1,1,1})", (): number => exponent_sum([[2, 1, 1, 1]]));
row("=KNOTS.KNOT_DETERMINANT(A1:D3)", (): number | string => knot_determinant(pd));
row("=KNOTS.JONES_POLYNOMIAL(A1:D3)", (): (number | string)[][] => jones_polynomial(pd));
row("=KNOTS.FOX_COLORING_COUNT(A1:D3,3)", (): number | string => fox_coloring_count(pd, 3));
row("=KNOTS.SEIFERT_CIRCLE_COUNT(A1:D3)", (): number => seifert_circle_count(pd));
row("=KNOTS.FOX_COLORING_COUNT(A1:D3,4)", (): number | string => fox_coloring_count(pd, 4));
// Exercise the same error mapping for an unsupported module call, without Excel.
row("bad_call (diagnostic)", (): unknown => call((): unknown => knots.f64.call("unknown", [])));
