Previously uncaught: 3; killed by this row: 0; equivalent: 3.

All three packet mutations preserve the public result for every valid input.
The locations below use the current source lines, which match the packet.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/braids.rs:83`, `braid_closure` | `>` to `>=` | `BraidWord` has private fields, its constructor rejects zero letters, and `letters()` excludes unused storage, so both comparisons select exactly the positive letters. |
| `src/poly.rs:421`, `LaurentPoly::checked_mul` | `||` to `&&` | With exactly one zero operand the convolution performs no coefficient operations, `used` is the nonzero length minus one, and `build` returns canonical zero before checking exponents or capacity. |
| `src/poly.rs:432`, `LaurentPoly::checked_mul` | `-` to `/` | Rust precedence changes `self.len + other.len - 1` to `self.len + other.len / 1`, adding one zero slot after the last product coefficient, which fits the 256-slot scratch buffer and is trimmed by `build`. |

For the last row, the zero-operand guard ensures both lengths are in 1..=128;
the mutated slice length is therefore at most 256, while the last possible
nonzero coefficient is at index `self.len + other.len - 2`, at most 254.
Coefficient arithmetic and error ordering before `build` are unchanged.

For the middle row, both-zero inputs still return immediately, and nonzero
inputs take exactly the original path; with exactly one zero input, the
remaining length is in 1..=128, so subtracting one cannot underflow and the
all-zero slice stays within scratch capacity.

Boundary coverage in `tests/mutants_4_poly_braids.rs`:

- Given zero and extreme coefficients or exponents, when multiplied in either
  order, then the result is canonical zero
  (`zero_product_at_exponent_and_coefficient_limits`).
- Given polynomial lengths 1, 2 and 128, when multiplied by one in either
  order, then all coefficients and exponent bounds survive
  (`multiplication_by_one_preserves_boundary_terms`).
- Given letters at the sign boundary, when constructed and closed, then zero
  is rejected and the single positive or negative crossing keeps its writhe
  (`closure_sign_boundary_excludes_zero`).

These tests characterize the relevant contracts; they cannot distinguish the
equivalent mutations, and no production defect or production change is needed.

Validation uses cargo-mutants 27.1.0, offline, with two workers to respect the
repository CPU limit. The complete audit tested 167 mutations: 160 caught,
four unviable, exactly the three equivalents above missed, and no timeouts.
The follow-up used `--iterate` to reuse the 164 caught or unviable cases and
rechecked all three survivors against the added tests: exactly those three
were missed again, with no timeouts. All mutation artifacts stay under `target/`.

The focused test command is
`nice -n 10 cargo test --offline --locked -j 2 --test mutants_4_poly_braids`;
all four tests (including the shared helper) pass in 0.07 seconds total.

The project gate passes the Rust checks (including host no_std tests and the
microcontroller build), C tests, Go checks, Perl tests, WebAssembly replay,
Python tests, MATLAB tests and Excel tests, then exits 1 at the existing XLL
`clang-tidy` include-cleaner errors: missing direct `size_t` headers in
`excel-xll/src/xll.c:75` and `excel-xll/tests/harness.c:40`, and an unused
`<inttypes.h>` include in `excel-xll/tests/harness.c:102`.
Those files are outside this test-only task's scope and were not changed;
the gate does not reach `GATE GREEN`. No checks were disabled.
The required post-audit gate run reproduces the same three XLL errors.
