import { KnotsError, STATUS } from "../../wasm/js/knots.js";
import type { BraidInput, Diagram, DiagramInput, Laurent } from "../../wasm/js/knots.js";
import { call, engine } from "./engine.ts";

type Cell = number | string;

function diagram(pd: number[][], limit = 64): DiagramInput {
  if (
    pd.length > limit ||
    pd.some(
      (row): boolean =>
        row.length !== 4 ||
        row.some((label): boolean => !Number.isInteger(label) || label < 1 || label > 128),
    )
  ) {
    throw new KnotsError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      "pd",
      `expected 0..${limit} rows of four integer labels in 1..128`,
    );
  }
  return pd;
}

function integer(value: bigint): Cell {
  return value >= -BigInt(Number.MAX_SAFE_INTEGER) && value <= BigInt(Number.MAX_SAFE_INTEGER)
    ? Number(value)
    : value.toString();
}

function polynomial(value: Laurent): Cell[][] {
  return [[value.low, value.len, ...value.coeffs.map(integer)]];
}

/**
 * The symmetric Alexander polynomial in t, normalized at t = 1.
 * @customfunction ALEXANDER_POLYNOMIAL
 * @param pd Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128.
 * @returns Dimensionless one-row array: low exponent, coefficient count, then coefficients in t; wide integers are digit text.
 */
export function alexander_polynomial(pd: number[][]): Cell[][] {
  return call((): Cell[][] => polynomial(engine().f64.alexanderPolynomial(diagram(pd, 20))));
}

/**
 * The Conway polynomial in z.
 * @customfunction CONWAY_POLYNOMIAL
 * @param pd Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128.
 * @returns Dimensionless one-row array: low exponent, coefficient count, then coefficients in z; wide integers are digit text.
 */
export function conway_polynomial(pd: number[][]): Cell[][] {
  return call((): Cell[][] => polynomial(engine().f64.conwayPolynomial(diagram(pd, 20))));
}

/**
 * The knot determinant, the absolute Alexander value at -1.
 * @customfunction KNOT_DETERMINANT
 * @param pd Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128.
 * @returns Dimensionless unsigned integer; values above 2^53 - 1 are digit text.
 */
export function knot_determinant(pd: number[][]): Cell {
  return call((): Cell => integer(engine().f64.knotDeterminant(diagram(pd, 20))));
}

/**
 * The Arf invariant, the Conway coefficient of z^2 modulo 2.
 * @customfunction ARF_INVARIANT
 * @param pd Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128.
 * @returns Dimensionless integer 0 or 1.
 */
export function arf_invariant(pd: number[][]): number {
  return call((): number => engine().f64.arfInvariant(diagram(pd, 20)));
}

function checked(value: number, name: string, low: number, high: number): number {
  if (!Number.isInteger(value) || value < low || value > high) {
    throw new KnotsError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      `expected integer ${low}..${high}`,
    );
  }
  return value;
}
function braid(range: number[][]): BraidInput {
  const [strands = NaN, ...letters] = range.flat();
  checked(strands, "strands", 2, 16);
  checked(letters.length, "letters", 0, 64);
  for (const letter of letters) {
    checked(Math.abs(letter), "letters", 1, strands - 1);
  }
  return { strands, letters };
}
function diagramResult(value: Diagram): number[] {
  return [value.count, ...value.crossings.flat(), ...value.signs];
}

function reduced(b: number[][]): number[][] {
  const value = engine().f64.handleReduce(braid(b));
  return [[value.strands, value.len, ...value.letters]];
}
function removed(pd: number[][]): number[][] {
  const value = engine().f64.removeKinks(diagram(pd));
  return [[...diagramResult(value.pd), value.removed]];
}

/** The oriented closure; every strand must participate.
 * @customfunction BRAID_CLOSURE
 * @param b Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.
 * @returns Dimensionless row: crossing count, crossing labels row by row, then signs.
 */
export function braid_closure(b: number[][]): number[][] {
  return call((): number[][] => [diagramResult(engine().f64.braidClosure(braid(b)))]);
}

/** The signed letter count.
 * @customfunction EXPONENT_SUM
 * @param b Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.
 * @returns Dimensionless integer in -64..64.
 */
export function exponent_sum(b: number[][]): number {
  return call((): number => engine().f64.exponentSum(braid(b)));
}

/** The exact number of Fox colourings, including constant ones.
 * @customfunction FOX_COLORING_COUNT
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @param p Dimensionless prime in 2..65535.
 * @returns Dimensionless integer; wide integers are digit text.
 */
export function fox_coloring_count(pd: number[][], p: number): Cell {
  return call((): Cell =>
    integer(engine().f64.foxColoringCount(diagram(pd), checked(p, "p", 0, 4294967295))),
  );
}

/** Tests for a nonconstant 3-colouring.
 * @customfunction IS_TRICOLORABLE
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_tricolorable(pd: number[][]): boolean {
  return call((): boolean => engine().f64.isTricolorable(diagram(pd)));
}

/** The exact number of colourings modulo n.
 * @customfunction FOX_COLORING_COUNT_MOD
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @param n Dimensionless modulus in 2..65535.
 * @returns Dimensionless integer; wide integers are digit text.
 */
export function fox_coloring_count_mod(pd: number[][], n: number): Cell {
  return call((): Cell =>
    integer(engine().f64.foxColoringCountMod(diagram(pd), checked(n, "n", 0, 4294967295))),
  );
}

/** Tests for a nonconstant colouring modulo n.
 * @customfunction IS_FOX_COLORABLE
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @param n Dimensionless modulus in 2..65535.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_fox_colorable(pd: number[][], n: number): boolean {
  return call((): boolean =>
    engine().f64.isFoxColorable(diagram(pd), checked(n, "n", 0, 4294967295)),
  );
}

/** Handle reduction with a 4096-letter work limit.
 * @customfunction HANDLE_REDUCE
 * @param b Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.
 * @returns Dimensionless row: strands, letter count, then at most 64 letters.
 */
export function handle_reduce(b: number[][]): number[][] {
  return call((): number[][] => reduced(b));
}

/** Tests whether the braid is the identity.
 * @customfunction IS_TRIVIAL_BRAID
 * @param b Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_trivial_braid(b: number[][]): boolean {
  return call((): boolean => engine().f64.isTrivialBraid(braid(b)));
}

/** Tests equality of braids with the same strand count.
 * @customfunction BRAIDS_EQUAL
 * @param a Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.
 * @param b Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.
 * @returns Dimensionless TRUE or FALSE.
 */
export function braids_equal(a: number[][], b: number[][]): boolean {
  return call((): boolean => engine().f64.braidsEqual(braid(a), braid(b)));
}

/** Compares braids of the same strand count in Dehornoy order.
 * @customfunction SIGMA_COMPARE
 * @param a Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.
 * @param b Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.
 * @returns Dimensionless -1, 0 or 1.
 */
export function sigma_compare(a: number[][], b: number[][]): number {
  return call((): number => engine().f64.sigmaCompare(braid(a), braid(b)));
}

/** The unreduced Burau matrix over Laurent polynomials in t.
 * @customfunction BURAU_MATRIX
 * @param b Dimensionless range read row by row: strands 2..16, then 0..64 signed nonzero letters with absolute value below strands.
 * @returns Dimensionless row: entries row by row, each low exponent, count, coefficients; wide integers are digit text.
 */
export function burau_matrix(b: number[][]): Cell[][] {
  return call((): Cell[][] => [
    engine()
      .f64.burauMatrix(braid(b))
      .flatMap((row): Cell[] => row.flatMap((entry): Cell[] => polynomial(entry).flat())),
  ]);
}

/** The number of link components, one for the empty code.
 * @customfunction COMPONENT_COUNT
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless integer.
 */
export function component_count(pd: number[][]): number {
  return call((): number => engine().f64.componentCount(diagram(pd)));
}

/** The signed crossing sum.
 * @customfunction WRITHE
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless integer.
 */
export function writhe(pd: number[][]): number {
  return call((): number => engine().f64.writhe(diagram(pd)));
}

/** Half the signed crossing sum between distinct components.
 * @customfunction LINKING_NUMBER
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @param i Dimensionless zero-based component index, below component count.
 * @param j Dimensionless zero-based component index, below component count and different from i.
 * @returns Dimensionless integer.
 */
export function linking_number(pd: number[][], i: number, j: number): number {
  return call((): number =>
    engine().f64.linkingNumber(
      diagram(pd),
      checked(i, "i", 0, 4294967295),
      checked(j, "j", 0, 4294967295),
    ),
  );
}

/** The Kauffman bracket, with unknot value one.
 * @customfunction KAUFFMAN_BRACKET
 * @param pd Dimensionless crossing labels, four per row; 0..24 crossings, labels 1..128.
 * @returns Dimensionless row: low exponent, count, coefficients in A; wide integers are digit text.
 */
export function kauffman_bracket(pd: number[][]): Cell[][] {
  return call((): Cell[][] => polynomial(engine().f64.kauffmanBracket(diagram(pd))));
}

/** The writhe-normalized Jones polynomial.
 * @customfunction JONES_POLYNOMIAL
 * @param pd Dimensionless crossing labels, four per row; 0..24 crossings, labels 1..128.
 * @returns Dimensionless row: low exponent, count, coefficients in s = t^(1/2); wide integers are digit text.
 */
export function jones_polynomial(pd: number[][]): Cell[][] {
  return call((): Cell[][] => polynomial(engine().f64.jonesPolynomial(diagram(pd))));
}

/** Counts circles after all A-smoothings.
 * @customfunction ALL_A_STATE_CIRCLES
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless integer.
 */
export function all_a_state_circles(pd: number[][]): number {
  return call((): number => engine().f64.allAStateCircles(diagram(pd)));
}

/** Counts circles after all B-smoothings.
 * @customfunction ALL_B_STATE_CIRCLES
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless integer.
 */
export function all_b_state_circles(pd: number[][]): number {
  return call((): number => engine().f64.allBStateCircles(diagram(pd)));
}

/** Tests whether each A-smoothing joins distinct state circles.
 * @customfunction IS_PLUS_ADEQUATE
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_plus_adequate(pd: number[][]): boolean {
  return call((): boolean => engine().f64.isPlusAdequate(diagram(pd)));
}

/** Tests whether each B-smoothing joins distinct state circles.
 * @customfunction IS_MINUS_ADEQUATE
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_minus_adequate(pd: number[][]): boolean {
  return call((): boolean => engine().f64.isMinusAdequate(diagram(pd)));
}

/** The HOMFLY-PT polynomial in v and z.
 * @customfunction HOMFLY_POLYNOMIAL
 * @param pd Dimensionless crossing labels, four per row; 0..20 crossings, labels 1..128.
 * @returns Dimensionless row of coefficients: v -32..31, each z -12..19; wide integers are digit text.
 */
export function homfly_polynomial(pd: number[][]): Cell[][] {
  return call((): Cell[][] => [
    engine()
      .f64.homflyPolynomial(diagram(pd))
      .coeffs.flatMap((row): Cell[] => row.map(integer)),
  ]);
}

/** The Morton-Franks-Williams braid index lower bound.
 * @customfunction BRAID_INDEX_LOWER_BOUND
 * @param pd Dimensionless crossing labels, four per row; 0..20 crossings, labels 1..128.
 * @returns Dimensionless integer.
 */
export function braid_index_lower_bound(pd: number[][]): number {
  return call((): number => engine().f64.braidIndexLowerBound(diagram(pd)));
}

/** The mirror diagram with labels preserved.
 * @customfunction MIRROR
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless row: crossing count, crossing labels row by row, then signs.
 */
export function mirror(pd: number[][]): number[][] {
  return call((): number[][] => [diagramResult(engine().f64.mirror(diagram(pd)))]);
}

/** Counts circles after oriented smoothing.
 * @customfunction SEIFERT_CIRCLE_COUNT
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless integer.
 */
export function seifert_circle_count(pd: number[][]): number {
  return call((): number => engine().f64.seifertCircleCount(diagram(pd)));
}

/** Tests alternating over and under passes on every component.
 * @customfunction IS_ALTERNATING
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless TRUE or FALSE.
 */
export function is_alternating(pd: number[][]): boolean {
  return call((): boolean => engine().f64.isAlternating(diagram(pd)));
}

/** Counts Reidemeister I kinks.
 * @customfunction KINK_COUNT
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless integer.
 */
export function kink_count(pd: number[][]): number {
  return call((): number => engine().f64.kinkCount(diagram(pd)));
}

/** Removes Reidemeister I kinks one at a time.
 * @customfunction REMOVE_KINKS
 * @param pd Dimensionless crossing labels, four per row; 0..64 crossings, labels 1..128.
 * @returns Dimensionless row: crossing count, crossing labels row by row, signs, then crossing-free circles less one if empty.
 */
export function remove_kinks(pd: number[][]): number[][] {
  return call((): number[][] => removed(pd));
}
