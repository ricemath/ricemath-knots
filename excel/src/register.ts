import { load } from "../../wasm/js/knots.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  ALEXANDER_POLYNOMIAL: functions.alexander_polynomial,
  CONWAY_POLYNOMIAL: functions.conway_polynomial,
  KNOT_DETERMINANT: functions.knot_determinant,
  ARF_INVARIANT: functions.arf_invariant,
  BRAID_CLOSURE: functions.braid_closure,
  EXPONENT_SUM: functions.exponent_sum,
  FOX_COLORING_COUNT: functions.fox_coloring_count,
  IS_TRICOLORABLE: functions.is_tricolorable,
  FOX_COLORING_COUNT_MOD: functions.fox_coloring_count_mod,
  IS_FOX_COLORABLE: functions.is_fox_colorable,
  HANDLE_REDUCE: functions.handle_reduce,
  IS_TRIVIAL_BRAID: functions.is_trivial_braid,
  BRAIDS_EQUAL: functions.braids_equal,
  SIGMA_COMPARE: functions.sigma_compare,
  BURAU_MATRIX: functions.burau_matrix,
  COMPONENT_COUNT: functions.component_count,
  WRITHE: functions.writhe,
  LINKING_NUMBER: functions.linking_number,
  KAUFFMAN_BRACKET: functions.kauffman_bracket,
  JONES_POLYNOMIAL: functions.jones_polynomial,
  ALL_A_STATE_CIRCLES: functions.all_a_state_circles,
  ALL_B_STATE_CIRCLES: functions.all_b_state_circles,
  IS_PLUS_ADEQUATE: functions.is_plus_adequate,
  IS_MINUS_ADEQUATE: functions.is_minus_adequate,
  HOMFLY_POLYNOMIAL: functions.homfly_polynomial,
  BRAID_INDEX_LOWER_BOUND: functions.braid_index_lower_bound,
  MIRROR: functions.mirror,
  SEIFERT_CIRCLE_COUNT: functions.seifert_circle_count,
  IS_ALTERNATING: functions.is_alternating,
  KINK_COUNT: functions.kink_count,
  REMOVE_KINKS: functions.remove_kinks,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_knots_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
      "#N/A": CustomFunctions.ErrorCode.notAvailable,
      "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
    };
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
