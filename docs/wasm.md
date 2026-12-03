# WebAssembly module and JavaScript wrapper

The crate `wasm/` (`ricemath-knots-wasm`, not published) builds a WebAssembly module with a plain C ABI.
It has no import and no wasm-bindgen. Every argument and result is a list of f64 values.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module `wasm/` with the call export for 31 functions, and this document | done |
| 2 | JavaScript wrapper | not yet |
| 3 | Gate step with the types check and the fixture replay | not yet |
| 4 | Document and example | not yet |

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-knots-wasm`.

### Exports

| Export | Meaning |
| --- | --- |
| `rm_knots_wasm_args(count) -> u32` | Size the argument list to `count` f64 values and return its address; 0 if `count` is above 16777216. |
| `rm_knots_wasm_call(function) -> i32` | Call function number `function` on the argument list; returns the status. |
| `rm_knots_wasm_result_ptr() -> u32` | Address of the result list. |
| `rm_knots_wasm_result_len() -> u32` | Number of f64 values in the result list; 0 after an error. |
| `rm_knots_wasm_error_ptr() -> u32` | Address of the error detail record. |
| `rm_knots_wasm_function_count() -> u32` | Number of functions (31). |
| `rm_knots_wasm_function_name(function) -> u32` | Address of a NUL-terminated name, or 0. |
| `rm_knots_wasm_status_name(status) -> u32` | Address of a NUL-terminated status name. |
| `rm_knots_wasm_version() -> u32` | Address of the NUL-terminated core version. |

An address is a 32-bit offset into the linear memory. Read the lists again after every call: a call or a new
`rm_knots_wasm_args` can move them, and the memory can grow.

### Call order

1. `rm_knots_wasm_args(count)`, then write the `count` f64 values at the address.
2. `rm_knots_wasm_call(function)`.
3. On status 0, read `rm_knots_wasm_result_len()` f64 values at `rm_knots_wasm_result_ptr()`.
4. On another status, read the detail record at `rm_knots_wasm_error_ptr()`.

### Record layout

The detail record is `RmKnotsErrorDetail` of the C library (`docs/c-api.md`): `code` i32 at 0, `set` u32 at 4,
`expected` u64 at 8, `found` u64 at 16, `index` u64 at 24, `expected_value` f64 at 32, `found_value` f64 at 40,
`field` 32 bytes at 48, `reason` 128 bytes at 80; size 208. Text is NUL-terminated UTF-8.

### Status codes

Status 0 is success. A core error gives the C code of the C library: kind + 256 * (argument position + 1), with
kind 1 `invalid_input`, 2 `no_value`, 5 `unknown_error`. Status 100 is `bad_call` (`RM_KNOTS_WASM_BAD_CALL`):
a wrong count of values, an unknown function number, a value that is not a small integer, or a list above
16777216 values. After status 100 the result list is empty and the detail record has code 100.

### Value encoding

- A count, a flag (0 or 1), a small integer or an exponent is a plain f64.
- An integer that may be wider than 53 bits (a coefficient, a determinant, a colouring count) is its 64-bit
  pattern in the slot (`f64::from_bits`); a signed value is the two's complement pattern. The wrapper gives `BigInt`.
- A 128-bit count is two slots: the low 64 bits, then the high 64 bits.
- A diagram `pd` argument is 4n crossing labels (n = the length divided by 4), always the last part of the list.
  A scalar argument comes before the diagram, in call order.
- A braid `b` argument is `strands` then the letters (the rest of the list).
- Two braids `a`, `b`: `letters of a` (count), `strands a`, the letters of a, `strands b`, the letters of b.
- A Laurent polynomial result is `low`, `len`, then `len` coefficients as bit patterns.
- A diagram result is `n`, 4n labels, then n signs.
- A two-variable polynomial result is the term count, then per term `v`, `z`, the coefficient as bit pattern.

### Function numbers

| No | Name | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `alexander_polynomial` | pd | Laurent |
| 1 | `conway_polynomial` | pd | Laurent |
| 2 | `knot_determinant` | pd | 1 slot, bit pattern |
| 3 | `arf_invariant` | pd | 1 |
| 4 | `braid_closure` | b | diagram |
| 5 | `exponent_sum` | b | 1 |
| 6 | `fox_coloring_count` | p, pd | 2 (low, high) |
| 7 | `is_tricolorable` | pd | flag |
| 8 | `fox_coloring_count_mod` | n, pd | 2 (low, high) |
| 9 | `is_fox_colorable` | n, pd | flag |
| 10 | `handle_reduce` | b | strands, len, letters |
| 11 | `is_trivial_braid` | b | flag |
| 12 | `braids_equal` | a, b | flag |
| 13 | `sigma_compare` | a, b | -1, 0 or 1 |
| 14 | `burau_matrix` | b | strands squared Laurent results, row by row |
| 15 | `component_count` | pd | 1 |
| 16 | `writhe` | pd | 1 |
| 17 | `linking_number` | i, j, pd | 1 |
| 18 | `kauffman_bracket` | pd | Laurent |
| 19 | `jones_polynomial` | pd | Laurent |
| 20 | `all_a_state_circles` | pd | 1 |
| 21 | `all_b_state_circles` | pd | 1 |
| 22 | `is_plus_adequate` | pd | flag |
| 23 | `is_minus_adequate` | pd | flag |
| 24 | `homfly_polynomial` | pd | two-variable |
| 25 | `braid_index_lower_bound` | pd | 1 |
| 26 | `mirror` | pd | diagram |
| 27 | `seifert_circle_count` | pd | 1 |
| 28 | `is_alternating` | pd | flag |
| 29 | `kink_count` | pd | 1 |
| 30 | `remove_kinks` | pd | diagram, then the removed count |
