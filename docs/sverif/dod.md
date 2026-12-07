SVERIF definitions of done, written from the inputs only, 2026-12-06, base f358289

## Input limits

Read: PLAN.md (scope, design points C1 to C9, fixture format, routes, rows), AGENTS.md, all 14 files of
spec/ (header fields only: module, status, row, functions, range_note), the `pub use` lines of src/lib.rs, the
`#define` lines of capi/include/ricemath_knots.h, and the exported `func` names of go/. The names of the wasm
exports and Python functions are taken from the spec function lists (their sources were not listed).
Not available: the upstream sources (SnapPy, KnotTheory, Regina, pyknotid) are not installed and are on the
denylist, so route X exists only for sympy (421 rows, Alexander minor and rank mod p). Wherever "upstream
function" would be checked, the statement uses routes O, S and P instead. No download was tried (SKIPPED: network
fetch of upstream sources, not allowed by AGENTS.md section 1). The crate has no float: PLAN.md adjustment 1
removes f32/f64, so float edge cases (NaN, infinity, subnormal) and the f32 rule are "not applicable"; the
statements below replace them by integer limits (i64, u128, window) and state the f32 rule as "absent".
Note: src/lib.rs re-exports only the seed functions (C9); the other functions are public through their modules.

## Statements

Check key: CMD = a command output; ORC = fresh oracle point from tools/oracle, not in tests/fixtures/;
PROP = a property over generated diagrams; READ = reading a line.

### D1 Scope complete

| id | statement | input | check |
|---|---|---|---|
| D1.1 | `diagram` has `component_count`, `writhe`, `linking_number` with the spec signatures | spec/diagram.yaml functions; PLAN.md Seed | CMD: `grep -n 'pub fn' src/diagram.rs` |
| D1.2 | `braids` has `braid_closure`, `exponent_sum` | spec/braids.yaml | CMD: grep `pub fn` in src/braids.rs |
| D1.3 | `bracket` has `kauffman_bracket`, `jones_polynomial` | spec/bracket.yaml | CMD: grep |
| D1.4 | `bracket` has `all_a_state_circles`, `all_b_state_circles`, `is_plus_adequate`, `is_minus_adequate` | spec/adequacy.yaml | CMD: grep |
| D1.5 | `alexander` has `alexander_polynomial`, `conway_polynomial`, `knot_determinant` | spec/alexander.yaml | CMD: grep |
| D1.6 | `alexander` has `arf_invariant` | spec/arf.yaml | CMD: grep |
| D1.7 | `homfly` has `homfly_polynomial` and `braid_index_lower_bound` | spec/homfly.yaml, spec/braid_index.yaml | CMD: grep |
| D1.8 | `dehornoy` has `handle_reduce`, `is_trivial_braid`, `braids_equal`, `sigma_compare` | spec/dehornoy.yaml; PLAN.md Rows | CMD: grep |
| D1.9 | `dehornoy` has `burau_matrix` (PLAN.md lists Burau as a function under "later"; spec/burau.yaml is implemented: doc finding on PLAN.md, not a code finding) | spec/burau.yaml; PLAN.md "Later" list | READ: PLAN.md vs spec |
| D1.10 | `colorings` has `fox_coloring_count`, `is_tricolorable`, `fox_coloring_count_mod`, `is_fox_colorable` | spec/colorings.yaml, spec/coloring_mod.yaml | CMD: grep |
| D1.11 | `moves` has `mirror`, `seifert_circle_count`, `is_alternating`, `kink_count`, `remove_kinks` | spec/moves.yaml, spec/kinks.yaml | CMD: grep |
| D1.12 | Types and constants exist: `PdCode`, `Roles`, `BraidWord`, `LaurentPoly`, `Poly2`, `Error`, `MAX_CROSSINGS`=64, `MAX_LETTERS`=64, `MAX_STRANDS`=16, `MAX_BRACKET_CROSSINGS`=24, `MAX_HOMFLY_CROSSINGS`=20 | PLAN.md C1-C9, lib.rs `pub use` | CMD: grep `pub use\|pub const` src/lib.rs |
| D1.13 | Every function of D1.1 to D1.11 (30 in total) is callable through its module path | spec `functions` fields | CMD: a doc-test or `cargo doc` listing per module |
| D1.14 | Each function of the spec lists is either re-exported at the crate root or reachable by its module; the gap between lib.rs `pub use` (seed and some rows) and the rest is reported as a finding if C9 says the report row would add them and none did | PLAN.md C9 | READ: lib.rs vs spec lists |
| D1.15 | Each item of the PLAN.md "Later, not in 0.1" list is absent or marked unavailable: DT/Gauss input, multivariable Alexander, Kauffman two-variable polynomial, Khovanov, tree-width bracket, Lawrence-Krammer, knot tables | PLAN.md Later | CMD: grep each name in src/, expect none (Burau: see D1.9) |
| D1.16 | No `todo!`, `unimplemented!`, `unreachable!` standing for a missing feature, or "not implemented" error text in src/ | task D1 | CMD: `grep -rn 'todo!\|unimplemented!' src/` is empty |
| D1.17 | All 14 spec files have `status: implemented`; none is `planned` | spec/*.yaml | CMD: `grep -L 'status: implemented' spec/*.yaml` is empty |
| D1.18 | Upstream public functions (SnapPy, KnotTheory, Regina, pyknotid) are not compared: not installed and denied. Their scope is judged from PLAN.md only; any function named by DISC-6 (Alexander, Jones, HOMFLY-PT, Dehornoy word problem) exists | catalog row DISC-6 in the task | READ |
| D1.19 | Each spec has all 13 fields (name, module, status, row, functions, signatures, summary, fixture, formula, range_note, citations, validation, types) | task header | CMD: key check over spec/*.yaml |
| D1.20 | Every function in a spec `functions` list appears in the `signatures` field of that spec | spec fields | CMD: script over spec/ |

### D2 Formula correct (O, S, P routes; X where it exists)

| id | statement | input | check |
|---|---|---|---|
| D2.1 | `kauffman_bracket` equals the state sum with `<unknot>=1`, `delta=-A^2-A^-2`, A-smoothing joining (a,b),(c,d) at fresh diagrams of 3 to 12 crossings | PLAN.md C7; spec/bracket.yaml formula | ORC: fresh braid words through formulas.py |
| D2.2 | `jones_polynomial` equals `(-A^3)^(-w) <D>` with `A=t^(-1/4)`, returned in `s=t^(1/2)`, at fresh points | PLAN.md C7 | ORC |
| D2.3 | Jones of torus knots T(2,3), T(2,5), T(3,4) equals the closed form of route P | PLAN.md C7, route P | ORC with the closed-form generator |
| D2.4 | `alexander_polynomial` equals the Bareiss minor over Z[t] normalised symmetric with Delta(1)=1 at fresh knots | PLAN.md C7; spec/alexander.yaml | ORC |
| D2.5 | Alexander agrees with sympy 1.14.0 (route X) on the determinant of the minor at fresh knots | PLAN.md route X | ORC+X, if sympy is installed; else SKIPPED noted |
| D2.6 | `conway_polynomial` converts to Alexander by the substitution z = t^(1/2) - t^(-1/2) at fresh knots | spec/alexander.yaml | PROP |
| D2.7 | `knot_determinant` = abs(Alexander at t=-1) = abs(Jones at t=-1) | PLAN.md adjustment 4 | PROP |
| D2.8 | `arf_invariant` is 0 or 1 and equals the value of the Alexander polynomial at t=-1 modulo 8 rule (1 if det = ±3 mod 8, else 0) | spec/arf.yaml formula | ORC |
| D2.9 | `homfly_polynomial` satisfies `v^-1 P(L+) - v P(L-) = z P(L0)`, P(unknot)=1, at fresh diagrams up to 12 crossings | PLAN.md C7 | ORC |
| D2.10 | HOMFLY-PT reduces to Jones (v=t^-1, z=t^(1/2)-t^(-1/2)) and to Conway (v=1) | PLAN.md route P | PROP |
| D2.11 | `braid_index_lower_bound` is at most the strand count of a braid whose closure is given, and equals the MFW bound from the v-span: (v-span)/2 + 1 | spec/braid_index.yaml | ORC: fresh closures |
| D2.12 | `handle_reduce` returns a word equal as a braid (same Burau matrix; same faithful Artin action) at fresh words up to 64 letters | PLAN.md route S | ORC |
| D2.13 | `braids_equal` agrees with equality of the Artin action on the free group at fresh pairs | PLAN.md route S | ORC |
| D2.14 | `sigma_compare` is -1, 0, 1 and agrees with the Dehornoy order by the last-starting handle (route S) | PLAN.md route S | ORC |
| D2.15 | `burau_matrix` equals the unreduced Burau matrix computed by sympy for fresh words | spec/burau.yaml; route S | ORC |
| D2.16 | `fox_coloring_count(pd,p)` equals p^k with k = rank deficiency of the colouring matrix over GF(p), and equals a brute-force count at crossings up to 7 | PLAN.md route S, X | ORC+X |
| D2.17 | `fox_coloring_count_mod(pd,n)` equals the brute-force count for composite n at crossings up to 6 | spec/coloring_mod.yaml | ORC |
| D2.18 | `is_tricolorable` is true iff the count mod 3 is above 3 | spec/colorings.yaml | PROP |
| D2.19 | `mirror` followed by Jones gives `t -> t^-1`, and writhe changes sign | PLAN.md route P | PROP |
| D2.20 | `seifert_circle_count` equals the strand count of a braid closure and satisfies genus 2g = c - s + 1 for knots | spec/moves.yaml | ORC |
| D2.21 | `is_alternating` is true for the closure of a word with alternating letter signs on 2 strands and false for the closure of sigma1^2 sigma2^-1... only if the diagram is non-alternating by the over/under rule; checked against the rule on fresh diagrams | spec/moves.yaml | ORC |
| D2.22 | `kink_count` and `remove_kinks` keep Jones and Alexander unchanged (writhe-normalised Jones) | spec/kinks.yaml | PROP |
| D2.23 | `braid_closure` has C6 labels (strands up, +i positive, strand from position i over) and equals the oracle labels | PLAN.md C6 | ORC |
| D2.24 | `exponent_sum` equals sum of letter signs; `writhe(closure)` equals `exponent_sum` | spec/braids.yaml | PROP |
| D2.25 | `linking_number` equals half the sum of signs of crossings between components i and j, symmetric in i,j | spec/diagram.yaml | ORC |
| D2.26 | State circle counts equal circles of all-A and all-B smoothings (fresh oracle); `is_plus_adequate`/`is_minus_adequate` follow the circle rule | spec/adequacy.yaml | ORC |
| D2.27 | Tolerance is exact equality for every function (no float) | PLAN.md C1, fixture format | READ: no epsilon in src/ or tests |

### D3 Edges

| id | statement | input | check |
|---|---|---|---|
| D3.1 | Unknot (empty PdCode): bracket 1, Jones 1, Alexander 1, Conway 1, determinant 1, HOMFLY 1, components 1, writhe 0, Arf 0 | PLAN.md C2, C7 | CMD: one call each |
| D3.2 | `PdCode::new` refuses 65 crossings with `InvalidInput{name:"crossings"}` and accepts 64 | PLAN.md C2, C3 | CMD |
| D3.3 | `PdCode::new` refuses a label of 0 or above 2n, a label used three times, labels not consecutive, a non-planar code, a code with no defined orientation | PLAN.md C2 | CMD: one malformed code per rule |
| D3.4 | `BraidWord::new` refuses 1 and 17 strands, letter 0, a letter above strands-1, 65 letters; accepts 16 strands and 64 letters | PLAN.md fixture hard cases | CMD |
| D3.5 | `kauffman_bracket`/`jones_polynomial` refuse a 25-crossing diagram and accept 24 (range_note) | spec/bracket.yaml; C8 | CMD |
| D3.6 | Alexander, Conway, determinant, Arf refuse a 21-crossing knot and accept 20 | spec/alexander.yaml, arf.yaml; C8 | CMD |
| D3.7 | Those four functions refuse a link (2 or more components) with `InvalidInput` | PLAN.md adjustment 3 | CMD |
| D3.8 | `homfly_polynomial` and `braid_index_lower_bound` refuse 21 crossings; a result outside v in -32..=31, z in -12..=19 is `NoValue` | PLAN.md adjustment 2; spec/braid_index.yaml | CMD |
| D3.9 | `handle_reduce` is `NoValue` when the reduced word has more than 64 letters (fixture has a 66-letter case) and when work passes 4096 letters | spec/dehornoy.yaml; C8 | CMD: fresh word with 66-letter reduction |
| D3.10 | `burau_matrix` refuses 1 or 17 strands, a short `out` buffer; term capacity or i64 overflow is `NoValue` | spec/burau.yaml range_note | CMD |
| D3.11 | `fox_coloring_count` refuses p = 0, 1, 4, 65537, u32::MAX; accepts primes 2..13 and 65521; a count above u128 (nine split Hopf links at p=65521) is `NoValue` | PLAN.md hard cases; spec/colorings.yaml | CMD |
| D3.12 | `fox_coloring_count_mod` refuses n < 2 and n >= 2^16 with `InvalidInput{name:"n"}`; overflow is `NoValue` | spec/coloring_mod.yaml | CMD |
| D3.13 | `linking_number` refuses i or j at or above the component count, and j == i, with `InvalidInput` of that argument name | spec/diagram.yaml range_note; C3 | CMD |
| D3.14 | Split diagrams (two trefoils, Hopf links), links of 2, 3, 4 components and four one-crossing kinks give the same results as the oracle at fresh variants | PLAN.md hard cases | ORC |
| D3.15 | Every i64 coefficient overflow gives `NoValue`, never a wrapped value (C1): a diagram with a large determinant or count over i64 | PLAN.md C1 | CMD: constructed case, else READ checked ops |
| D3.16 | Both variants of `Error` (`InvalidInput`, `NoValue`) are reachable from a public call, and `Display` and `core::error::Error` are implemented | PLAN.md C3 | CMD |
| D3.17 | The Error `name` strings are only: crossings, roles, crossing, strands, letters, pd, b, i, j, p, t, n (and function argument names) | PLAN.md C3; spec/coloring_mod.yaml | CMD: collect names from fresh error calls |
| D3.18 | Float inputs (0, negative, NaN, infinity, subnormal, max finite, f32 loss): not applicable, the crate has no float; confirm no `f32`/`f64` in src/ | PLAN.md adjustment 1 | CMD: `grep -rn 'f32\|f64' src/` is empty |
| D3.19 | `mirror`, `seifert_circle_count`, `is_alternating`, `kink_count` accept every valid PdCode up to 64 crossings without error | spec/moves.yaml, kinks.yaml | CMD: 64-crossing closure |
| D3.20 | `braid_closure` of 16 strands, 64 letters works; a word that does not touch every strand position is refused or documented | spec/braids.yaml | CMD |

### D4 Properties

| id | statement | input | check |
|---|---|---|---|
| D4.1 | `jones(mirror(D))(t) = jones(D)(t^-1)` | PLAN.md C7 | PROP: 50 fresh diagrams |
| D4.2 | Alexander is symmetric (`Delta(t)=Delta(1/t)`) and `Delta(1)=1` | PLAN.md C7 | PROP |
| D4.3 | `Alexander(mirror(D)) = Alexander(D)` | field identity | PROP |
| D4.4 | Jones at t=1 is 1 for knots and `(-2)^(c-1)` for c components | field identity | PROP |
| D4.5 | The bracket is invariant under Reidemeister II and III and gains `-A^(±3)` per kink (R1) | Kauffman 1987 (PROVENANCE.md) | PROP: braid relations on fresh words |
| D4.6 | `braids_equal` is an equivalence relation; `sigma_compare` is antisymmetric, transitive and compatible with `braids_equal` (0 iff equal) | spec/dehornoy.yaml | PROP |
| D4.7 | Braid relations hold: `s_i s_j = s_j s_i` for |i-j|>1, `s_i s_(i+1) s_i = s_(i+1) s_i s_(i+1)`, `s_i s_i^-1` is trivial | PLAN.md route P | PROP via `braids_equal` |
| D4.8 | `handle_reduce` is idempotent and `is_trivial_braid(w)` iff `handle_reduce(w)` is empty | spec/dehornoy.yaml | PROP |
| D4.9 | The Burau matrix of a word is a product of the matrices of its letters and at t=1 is a permutation matrix | spec/burau.yaml | PROP |
| D4.10 | Fox count is a power of p and at least p (constant colourings); component count and count agree on split unions: count(D1 ⊔ D2) = count(D1)·count(D2) (the colourings of the two parts are independent); for a connected sum, count(D1 # D2) = count(D1)·count(D2)/p | spec/colorings.yaml | PROP |
| D4.11 | `fox_coloring_count_mod(pd, p)` equals `fox_coloring_count(pd, p)` for primes p | spec files | PROP |
| D4.12 | `writhe(mirror(D)) = -writhe(D)`; `linking_number(mirror)` negates | PLAN.md route P | PROP |
| D4.13 | `seifert_circle_count` and crossings give Euler characteristic: `s - n` parity matches components | field identity | PROP |
| D4.14 | `remove_kinks` returns a diagram with `kink_count = 0` and the stated removed count; never increases crossings | spec/kinks.yaml | PROP |
| D4.15 | An alternating reduced diagram: Jones span = crossing count (Kauffman, Murasugi, Thistlethwaite) | PROVENANCE.md papers | ORC: alternating closures |
| D4.16 | Adequacy: `is_plus_adequate` implies the max degree of the bracket is the stated value from all-A circles | spec/adequacy.yaml | PROP |
| D4.17 | Results do not depend on the label rotation or relabelling of a PD code (`from_oriented` canonical) | PLAN.md C4 | PROP |
| D4.18 | All functions are deterministic and allocation free (`no_std` build compiles with `--no-default-features`) | PLAN.md owner rules | CMD: `cargo build --no-default-features` |

### D5 Bindings agree (surfaces present on the base: C, wasm, Go pure, Go cgo, Python ctypes)

| id | statement | input | check |
|---|---|---|---|
| D5.1 | C header defines status codes OK 0, INVALID_INPUT 1, NO_VALUE 2, NULL_POINTER 3, PANIC 4, UNKNOWN_ERROR 5 and the limits (64, 64, 16, 128, Poly2 window -32..31, -12..19) equal to the Rust constants | capi/include/ricemath_knots.h `#define` | CMD: compare with Rust constants |
| D5.2 | C exposes every function of D1.1 to D1.11 (30), as `ricemath_knots_<name>` or the header's naming | spec function lists | CMD: `grep -o 'ricemath_knots_[a-z_0-9]*(' capi/include/ricemath_knots.h` vs the list |
| D5.3 | C maps Error::InvalidInput to 1, NoValue to 2, a null pointer argument to 3, a panic to 4 (no unwinding across FFI), a future variant to 5; the detail validity bits (1,2,4,8,16) are set only for filled fields | header `#define` | CMD: C program with a bad code, a null, an overflow |
| D5.4 | C replays tests/fixtures/exact.tsv with exact equality | fixture format | CMD: the C replay (not run by this row) |
| D5.5 | Go pure (go/) exports each function: AlexanderPolynomial, ConwayPolynomial, KnotDeterminant, ArfInvariant, KauffmanBracket, JonesPolynomial, AllAStateCircles, AllBStateCircles, IsPlusAdequate, IsMinusAdequate, NewBraidWord, BraidClosure, ExponentSum, FoxColoringCount, IsTricolorable, FoxColoringCountMod, IsFoxColorable, HandleReduce, IsTrivialBraid, BraidsEqual, SigmaCompare, BurauMatrix, ComponentCount, Writhe, LinkingNumber, HomflyPolynomial, BraidIndexLowerBound, Mirror, SeifertCircleCount, IsAlternating, KinkCount, RemoveKinks | go/*.go `^func [A-Z]` | CMD: `grep -n '^func [A-Z]' go/*.go` vs the list |
| D5.6 | Go pure returns the Go `error` from go/errors.go for InvalidInput and NoValue, and the same results as Rust at fixtures (exact, including `*big.Int` for counts above u64) | go/errors.go | CMD: `go test ./...` in go/ |
| D5.7 | Go cgo (go/cgo/knotscgo.go) exposes the same functions through the C library and maps codes 1 to 5 to distinct errors | go/cgo | CMD: grep, `go test` |
| D5.8 | Go pure and Go cgo give identical results at fresh points (differential) | go/, go/cgo/ | ORC |
| D5.9 | wasm (wasm/src/lib.rs, wasm/js/knots.js, knots.d.ts) exposes all functions with errors mapped to a thrown or tagged error carrying name and reason; counts above 2^53 are not lossy (BigInt or string) | wasm/js/knots.d.ts | CMD: grep exports; node script on fresh points |
| D5.10 | wasm results for polynomials equal Rust at fresh points; the 128-term and Poly2 window limits are kept | wasm/ | CMD: Node script |
| D5.11 | Python ctypes (python/ricemath_knots/) exposes every function in `__init__.pyi` and `_functions.py`, and maps codes to exceptions in `_errors.py` (one exception class per status, UNKNOWN_ERROR included) | python/ricemath_knots/ | CMD: compare `__all__` and `.pyi` with the list; fresh calls |
| D5.12 | Python integers do not overflow: counts above u64 and i64 coefficients are returned exactly | python/ | CMD: nine split Hopf links at p=65521 |
| D5.13 | Each binding's replay of tests/fixtures/exact.tsv gives exact equality (tolerance 0, route tolerance exact) | fixture format | CMD: each binding's replay target (SVERIF-2 may run them) |
| D5.14 | Each binding refuses the same inputs as Rust (D3.2 to D3.13), with the same argument name where the binding reports it | D3 | ORC: one refused input each, per binding |
| D5.15 | Any binding surface absent from the base (pyo3, SIMD, others in open rows) is not a finding | task D5 | READ: list of present surfaces in the report |

### D6 Docs

| id | statement | input | check |
|---|---|---|---|
| D6.1 | Each public function and type has a doc comment with the valid range, the crossing or letter limit and the error cases | spec range_note | CMD: `RUSTDOCFLAGS='-D missing_docs' cargo doc` and a read of 10 sampled items |
| D6.2 | Each public function cites its source (book or paper from PROVENANCE.md) with a locator that was read, or says `read: none` and `missing` as the specs do; no invented locator | AGENTS.md citation rule; specs `citations` | READ: every spec `citations` field |
| D6.3 | Each public function has one example that compiles and runs | task D6 | CMD: `cargo test --doc` |
| D6.4 | Units: the docs state that results are exact integers or exact Laurent polynomials, name the variable (`s=t^(1/2)` for Jones, `v`,`z` for HOMFLY) and the lowest exponent convention | PLAN.md C5, C7 | READ |
| D6.5 | The f32 rule (owner decision D45) is stated as not applicable (no float) in the crate docs; nothing claims an f32 or f64 behaviour | PLAN.md adjustment 1 | READ + CMD grep |
| D6.6 | PLAN.md is consistent with the code: Burau (D1.9), the report row and crate-root re-exports (D1.14), "Python package, other languages, the platform matrix" listed as later while bindings exist (outdated PLAN.md sentence: doc finding only) | PLAN.md Later list | READ |
| D6.7 | Code, comments and docs name no build machine, no development branch and no absolute machine path | AGENTS.md 1.6 | CMD: grep the user-home and branch patterns in src/ docs/ spec/ |
| D6.8 | PROVENANCE.md lists every source used; docs of each module name only listed sources and no denylisted code (SnapPy and the other denied sources are cited as not read) | PROVENANCE.md; AGENTS.md 1 | READ |
| D6.9 | The docs of each of the 5 binding surfaces list the functions and the error mapping | task D5 | READ: each README or doc file |

### D7 Tests mean what they say

| id | statement | input | check |
|---|---|---|---|
| D7.1 | tests/fixtures/exact.tsv has only the MANIFEST file set; every row comes from tools/oracle/gen_fixtures.py, not from a crate call | AGENTS.md 2; PLAN.md fixture format | CMD: regenerate and diff with the MANIFEST hash; READ the generator imports (no crate import) |
| D7.2 | The fixture has 20 functions and 1853 rows (error rows have `-` in o and x) as PLAN.md states; each function of D1 has at least one error row where the spec has an error | PLAN.md fixture format | CMD: `cut -f1 tests/fixtures/exact.tsv \| sort \| uniq -c` |
| D7.3 | No test uses a tolerance: comparisons are exact equality | PLAN.md fixture format | CMD: grep `epsilon\|tol\|approx` in tests/ and bindings' tests |
| D7.4 | No test is `#[ignore]`, `t.Skip`, `pytest.skip` or commented out without a reason string | task D7 | CMD: grep |
| D7.5 | No test builds its expected value by calling the function under test or another crate function | AGENTS.md 2 | READ: sample 10 tests |
| D7.6 | Every function has at least one test of an error row and one of a normal row; mutants run at the bar (done bar) | PLAN.md done bar | CMD: the mutation report, read by SVERIF-2 |
| D7.7 | `tools/gate.sh` ends with `GATE GREEN` and the lint tables (`tools/lint/`) are not weakened relative to the base | AGENTS.md; CLAUDE.md | CMD: gate run with run-local temporary and cache folders |
| D7.8 | Each test runs under 1 minute | owner standing rule 4 | CMD: `cargo test` timing |
| D7.9 | Route S checks (1117) and route P checks (245) of the generator ran and stop on any difference: the generator exits non-zero on a mismatch | PLAN.md routes | READ: the generator's exit path |
| D7.10 | The sympy route X claim (421 rows) matches the `x` column count | PLAN.md route X | CMD: count non-`-` x cells |
