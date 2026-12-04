import { KnotsError, STATUS } from "../../wasm/js/knots.js";
import type { DiagramInput, Laurent } from "../../wasm/js/knots.js";
import { call, engine } from "./engine.ts";

type Cell = number | string;

function diagram(pd: number[][]): DiagramInput {
  if (
    pd.length > 20 ||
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
      "expected 0..20 rows of four integer labels in 1..128",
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
  return call((): Cell[][] => polynomial(engine().f64.alexanderPolynomial(diagram(pd))));
}

/**
 * The Conway polynomial in z.
 * @customfunction CONWAY_POLYNOMIAL
 * @param pd Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128.
 * @returns Dimensionless one-row array: low exponent, coefficient count, then coefficients in z; wide integers are digit text.
 */
export function conway_polynomial(pd: number[][]): Cell[][] {
  return call((): Cell[][] => polynomial(engine().f64.conwayPolynomial(diagram(pd))));
}

/**
 * The knot determinant, the absolute Alexander value at -1.
 * @customfunction KNOT_DETERMINANT
 * @param pd Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128.
 * @returns Dimensionless unsigned integer; values above 2^53 - 1 are digit text.
 */
export function knot_determinant(pd: number[][]): Cell {
  return call((): Cell => integer(engine().f64.knotDeterminant(diagram(pd))));
}

/**
 * The Arf invariant, the Conway coefficient of z^2 modulo 2.
 * @customfunction ARF_INVARIANT
 * @param pd Dimensionless crossing labels, four per row; a knot with 0..20 crossings, labels 1..128.
 * @returns Dimensionless integer 0 or 1.
 */
export function arf_invariant(pd: number[][]): number {
  return call((): number => engine().f64.arfInvariant(diagram(pd)));
}
