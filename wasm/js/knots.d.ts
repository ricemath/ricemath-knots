/** A diagram contains crossing labels in the core's orientation convention. */
export type DiagramInput = ReadonlyArray<ReadonlyArray<number>>;
export type BraidInput = Readonly<{strands: number; letters: ReadonlyArray<number>}>;
export type Laurent = Readonly<{low: number; len: number; coeffs: ReadonlyArray<bigint>}>;
export type Diagram = Readonly<{count: number; crossings: DiagramInput; signs: ReadonlyArray<number>}>;
export type Braid = Readonly<{strands: number; len: number; letters: ReadonlyArray<number>}>;
export type Poly2 = Readonly<{coeffs: ReadonlyArray<ReadonlyArray<bigint>>}>;
export type BurauMatrix = ReadonlyArray<ReadonlyArray<Laurent>>;
export type RemovedKinks = Readonly<{pd: Diagram; removed: number}>;
export type Result = number | boolean | bigint | Laurent | Diagram | Braid | Poly2 | BurauMatrix | RemovedKinks;
export const STATUS: Readonly<{OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3;
  PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100}>;
export class KnotsError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export interface Functions {
  call(name: string, args: ReadonlyArray<number>): Result;
  alexanderPolynomial(pd: DiagramInput): Laurent;
  conwayPolynomial(pd: DiagramInput): Laurent;
  knotDeterminant(pd: DiagramInput): bigint;
  arfInvariant(pd: DiagramInput): number;
  braidClosure(b: BraidInput): Diagram;
  exponentSum(b: BraidInput): number;
  foxColoringCount(pd: DiagramInput, p: number): bigint;
  isTricolorable(pd: DiagramInput): boolean;
  foxColoringCountMod(pd: DiagramInput, n: number): bigint;
  isFoxColorable(pd: DiagramInput, n: number): boolean;
  handleReduce(b: BraidInput): Braid;
  isTrivialBraid(b: BraidInput): boolean;
  braidsEqual(a: BraidInput, b: BraidInput): boolean;
  sigmaCompare(a: BraidInput, b: BraidInput): number;
  burauMatrix(b: BraidInput): BurauMatrix;
  componentCount(pd: DiagramInput): number;
  writhe(pd: DiagramInput): number;
  linkingNumber(pd: DiagramInput, i: number, j: number): number;
  kauffmanBracket(pd: DiagramInput): Laurent;
  jonesPolynomial(pd: DiagramInput): Laurent;
  allAStateCircles(pd: DiagramInput): number;
  allBStateCircles(pd: DiagramInput): number;
  isPlusAdequate(pd: DiagramInput): boolean;
  isMinusAdequate(pd: DiagramInput): boolean;
  homflyPolynomial(pd: DiagramInput): Poly2;
  braidIndexLowerBound(pd: DiagramInput): number;
  mirror(pd: DiagramInput): Diagram;
  seifertCircleCount(pd: DiagramInput): number;
  isAlternating(pd: DiagramInput): boolean;
  kinkCount(pd: DiagramInput): number;
  removeKinks(pd: DiagramInput): RemovedKinks;
}
export type KnotsModule = Readonly<{version: string; exports: WebAssembly.Exports;
  functionNames: ReadonlyArray<string>; f64: Readonly<Functions>}>;
/** With no argument, loads the knots.wasm packaged next to knots.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<KnotsModule>;
