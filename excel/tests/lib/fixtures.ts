import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

type Cell = number | string;
export const files = ["exact", "adequacy", "arf", "braid_index", "burau", "coloring_mod", "kinks"];
export function numbers(field = "-"): number[] {
  return field === "-" ? [] : field.split(/[,;]/).map(Number);
}
export async function fixtures(): Promise<Map<string, string[]>> {
  const rows = new Map<string, string[]>();
  for (const file of files) {
    const path = file === "exact" ? "fixtures/exact" : `data/${file}`;
    const text = await readFile(new URL(`../../../tests/${path}.tsv`, import.meta.url), "utf8");
    for (const line of text.split("\n")) {
      if (!line || line.startsWith("#") || line.startsWith("function\t")) continue;
      const fields = line.split("\t");
      rows.set(`${file}:${String(fields[0])}:${String(fields[1])}`, fields);
    }
  }
  return rows;
}
export function argumentsOf(row: string[]): (number | number[][])[] {
  const [name = "", , pd = "-", words = "-", ints] = row;
  if (
    words !== "-" &&
    /^(braid_closure|exponent_sum|handle_reduce|is_trivial_braid|burau_matrix|braids_equal|sigma_compare)$/.test(
      name,
    )
  ) {
    return words
      .split("|")
      .map((word): number[][] => [word.split(":").flatMap((v): number[] => numbers(v))]);
  }
  return [pd === "-" ? [] : pd.split(";").map((v): number[] => numbers(v)), ...numbers(ints)];
}
export function bits(field: string): bigint[] {
  return field === "-" ? [] : field.split(",").map((v): bigint => BigInt(`0x${v}`));
}
export function numeric(value: bigint): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, value);
  return view.getFloat64(0);
}
function cell(value: bigint): Cell {
  return value >= -BigInt(Number.MAX_SAFE_INTEGER) && value <= BigInt(Number.MAX_SAFE_INTEGER)
    ? Number(value)
    : value.toString();
}
export function expected(name: string, field: string): unknown {
  const values = bits(field);
  let pos = 0;
  const take = (): bigint => {
    const value = values[pos++];
    assert.ok(value !== undefined);
    return value;
  };
  const number = (): number => numeric(take());
  const signed = (): Cell => cell(BigInt.asIntN(64, take()));
  const polynomial = (): Cell[] => {
    const low = number(),
      len = number();
    return [low, len, ...Array.from({ length: len }, signed)];
  };
  if (name === "knot_determinant") return cell(take());
  if (name.startsWith("fox_coloring_count")) {
    const low = take();
    return cell(low | (take() << 64n));
  }
  if (/^(is_|braids_equal)/.test(name)) return number() !== 0;
  if (/^(alexander_polynomial|conway_polynomial|kauffman_bracket|jones_polynomial)$/.test(name))
    return [polynomial()];
  if (name === "burau_matrix") {
    const result: Cell[] = [];
    while (pos < values.length) result.push(...polynomial());
    return [result];
  }
  if (name === "homfly_polynomial") {
    const coeffs: Cell[] = Array.from({ length: 2048 }, (): number => 0);
    const terms = number();
    for (let i = 0; i < terms; i++) {
      const v = number(),
        z = number();
      coeffs[(v + 32) * 32 + z + 12] = signed();
    }
    return [coeffs];
  }
  if (/^(braid_closure|handle_reduce|mirror|remove_kinks)$/.test(name))
    return [values.map(numeric)];
  return number();
}
