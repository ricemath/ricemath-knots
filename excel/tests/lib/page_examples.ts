import * as wrappers from "../../src/functions.ts";

type Cell = number | string | boolean;
type Wrapper = (...args: unknown[]) => unknown;
const functions = wrappers as unknown as Record<string, Wrapper | undefined>;

/** Replay a worksheet formula of the page through the add-in wrappers. */
export function cellText(value: Cell): string {
  if (typeof value === "number") return String(Number(value.toPrecision(12)));
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  return value;
}

/** Return the cell contents that a formula shows, as the page prints them. */
export function replay(formula: string, ranges: Readonly<Record<string, number[][]>>): string {
  if (formula.startsWith("=SUM(") && formula.endsWith(")")) {
    const inner = replay(`=${formula.slice(5, -1)}`, ranges);
    return String(inner.split("  ").reduce((sum, cell): number => sum + Number(cell), 0));
  }
  const match = /^=KNOTS\.([A-Z_]+)\((.*)\)$/.exec(formula);
  const name = match?.[1]?.toLowerCase();
  const wrapper = name === undefined ? undefined : functions[name];
  if (match?.[2] === undefined || wrapper === undefined) throw new Error(`bad formula ${formula}`);
  const args = match[2].split(/,(?![^{]*\})/).map((text): unknown => {
    const arg = text.trim();
    if (arg.startsWith("{")) {
      return arg
        .slice(1, -1)
        .split(";")
        .map((row): number[] => row.split(",").map(Number));
    }
    return ranges[arg] ?? Number(arg);
  });
  try {
    const value = wrapper(...args);
    const cells = (Array.isArray(value) ? value.flat() : [value]) as Cell[];
    return cells.map(cellText).join("  ");
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    return error.message;
  }
}

/** Build the three ranges that the page examples use, from braid words. */
export function pageRanges(
  closure: (braid: number[][]) => Cell[][],
): Record<string, number[][]> {
  const labels = (word: number[]): number[][] => {
    const row = closure([word])[0] as number[];
    const count = row[0] ?? 0;
    const flat = row.slice(1, 1 + 4 * count);
    return Array.from({ length: count }, (_, i): number[] => flat.slice(4 * i, 4 * i + 4));
  };
  return {
    "A1:D3": labels([2, 1, 1, 1]),
    "F1:I2": labels([2, 1, 1]),
    "K1:N1": labels([2, 1]),
  };
}

/** Return each `<!-- example: ... -->` pair of a page: formula lines and the shown cells. */
export function pageExamples(document: string): { id: string; formula: string; shown: string }[] {
  const found = document.matchAll(/<!-- example: (\S+) -->\n```text\n(=[^\n]*)\n([^\n]*)\n```/g);
  return [...found].map((m): { id: string; formula: string; shown: string } => ({
    id: m[1] ?? "",
    formula: m[2] ?? "",
    shown: m[3] ?? "",
  }));
}
