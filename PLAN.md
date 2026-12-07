# PLAN: ricemath-knots

Status 2026-12-01: 0.1.0 ready for the owner's publish (`docs/release-checklist-0.1.md`). The rows
below belong to the SkyBuild project of this repository; a row key is written here by its tail
(the service adds the project prefix `KNOTS-`). Nothing is published. Plan source: the owner's
`ricemathplan` directory (domains/disc-discrete-esoteric.md row DISC-6; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate is worth it (risk and overlap of row DISC-6)

1. The tools with these invariants are Python and C programs under the GPL (SnapPy, the plan says: do not read) or computer algebra systems; a permissive, dependency-free Rust core has no direct rival known to the seed (crates.io was not searched: no network).
2. The invariants are exact integers, so every value has an equality check against two independent Python routes (state sum and Temperley-Lieb algebra, skein recursion and Hecke algebra, Bareiss and Burau, two handle strategies and the faithful Artin action).
3. The table licence risk of the plan (KnotInfo, Knot Atlas) is avoided: the crate ships no table; every value comes from a diagram that the caller gives, and the fixtures are made from braid words and small codes written in the generator.
4. `no_std`, no allocation, no dependency: it fits calculator pages, WebAssembly and education tools (the plan rates the reach as small; the cost is one size-M crate).
5. The diagram checks (planarity, orientation from the labels) make wrong input an error, never a wrong invariant.

## Scope of release 0.1

- Diagrams: `PdCode` (at most `MAX_CROSSINGS = 64` crossings, labels `1..=128` in `u8`) and the
  closure of a `BraidWord` (at most 16 strands and 64 letters).
- Seed: the component count, the writhe, the linking number, the braid closure, the exponent sum;
  the diagram edits `switched`, `smoothed`, `from_oriented` that the rows use.
- Rows: the Kauffman bracket and the Jones polynomial (at most 24 crossings); the Alexander and
  Conway polynomials and the determinant of a knot (at most 20 crossings); the HOMFLY-PT polynomial
  (at most 20 crossings); the braid word problem, the reduced word and the Dehornoy order by handle
  reduction; Fox colourings and tricolourability; the mirror image, the Seifert circle count and
  the alternating test.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; `no_std` with the default
feature `std`; no allocation; no unsafe code; `publish = false` until the owner publishes; no
dependency and no dev-dependency; lint standard v1 from the first commit.

Adjustments to the plan row DISC-6 (2026-12-01):

1. No `f32`/`f64` and no `Float` trait: every invariant of the row is an exact integer or an exact
   polynomial, so the crate has no float and does not need `libm` (no dependency at all).
2. "HOMFLY-PT (small crossings)" is fixed as at most 20 crossings (the skein recursion has at most
   `2^n` leaves) and the exponent window of `Poly2` (`v` in -32..=31, `z` in -12..=19); a result
   outside the window is `Error::NoValue`.
3. The Alexander and Conway polynomials and the determinant are for knots only in 0.1 (the
   multivariable Alexander polynomial and the Conway potential of links are later).
4. Fox colourings and the mirror image, Seifert circles and the alternating test are added: they are
   small, they give independent checks of the determinant and the Jones polynomial, and the plan row
   names no other diagram tools.
5. KnotInfo and Knot Atlas data are NOT used. Their licences were not read in the seed session, so
   no table row ships; a later table import needs the owner's licence decision first.

Later, not in 0.1: DT and Gauss codes as input (they need a planar realization step); link
diagrams with crossing-free components; the multivariable Alexander polynomial; the Kauffman
two-variable polynomial; Khovanov homology; faster bracket algorithms (tree width); the
Lawrence-Krammer representation as a function; knot tables (owner licence decision); calculator
pages, the platform matrix. (The Burau matrix is `dehornoy::burau_matrix`; the C library and the
bindings are in `capi/`, `python/`, `go/`, `perl/`, `wasm/`, `matlab/`, `excel/` and `excel-xll/`.)

## Design points

| # | Point |
|---|---|
| C1 | No float: exact integers only. Coefficients are `i64` with checked arithmetic; an overflow is `Error::NoValue`, never a wrapped value. |
| C2 | `PdCode` and `BraidWord` are `Copy` fixed arrays. `PdCode::new` checks: at most 64 crossings; each label of `1..=2n` twice; planar (faces of the rotation system = `n + 2k` for `k` pieces); per component the labels are consecutive and grow along exactly one direction, in which every under pass goes from `a` to `c` (a two-edge component with no under pass is refused). The sign: positive when the over strand goes from `d` to `b`. The empty code is the unknot. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Names: `crossings` (PdCode::new), `roles`, `crossing`, `strands`, `letters`, and the argument names of the functions (`pd`, `b`, `i`, `j`, `p`, `t`). |
| C4 | Relabelling (`PdCode::from_oriented`): the components in the order of their smallest id, each from its smallest id along the orientation, labels from 1. `smoothed` and `braid_closure` use it, so their labels are defined. |
| C5 | `LaurentPoly`: at most 128 terms from the lowest to the highest exponent, `i64`. `Poly2`: a fixed window of `v` and `z` exponents, `i64`, 16 KB. |
| C6 | Braid closure: the strands go up; letter `+i` is a positive crossing where the strand from position `i` goes over; the edge ids and the closure rule are in the doc of `braid_closure`; the Python oracle builds the same labels. |
| C7 | Conventions of the invariants: `<unknot> = 1`, `delta = -A^2 - A^-2`, A-smoothing joins `(a, b)` and `(c, d)`; `V = (-A^3)^(-w) <D>` with `A = t^(-1/4)`, returned in `s = t^(1/2)`; `Delta` symmetric with `Delta(1) = 1`; `v^-1 P(L+) - v P(L-) = z P(L0)`, `P(unknot) = 1`. The torus knots give the textbook closed forms (route P). |
| C8 | Limits are stated per function and each limit has a fixture error row: bracket 24, Alexander 20, HOMFLY-PT 20 crossings; handle reduction work 4096 letters; a reduced word above 64 letters is `NoValue`. |
| C9 | One public module per row (`bracket`, `alexander`, `homfly`, `dehornoy`, `colorings`, `moves`), declared in the seed. A stub holds only its doc (row, signatures, input rules, method). Only the seed functions are re-exported at the crate root now; the report row adds the others, so no function row edits `src/lib.rs`. |

## Fixture format: exact values only

One file, written by `tools/oracle/gen_fixtures.py` with its MANIFEST: `tests/fixtures/exact.tsv`
(1853 rows; 20 functions), columns `function case pd braid ints error o x`. `pd` is
`a,b,c,d;a,b,c,d` (`-`: the unknot code), `braid` is `strands:letters` (two braids with `|`),
`ints` the integer arguments. `o` holds exact integers: a Laurent polynomial as its lowest exponent
and its coefficients; a HOMFLY-PT polynomial as `vlo;zlo;vn;zn` and the coefficients row-major; a
PD code as `n` and `a;b;c;d;sign` per crossing; a braid word as strands and letters; a bool as 0 or
1; an ordering as -1, 0, 1. The check is equality with `o` and with `x` (route X) where the row has
one. There is no `values.tsv`: no result is a float (graphinv has both files; here only the exact
one is needed). Error rows (`NoValue`, `InvalidInput:<name>`) have `-` in `o` and `x`.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written
from the definitions (`PROVENANCE.md`). Each spec cites its books and papers with `read: none` and
the locator `missing`. No code of SnapPy, KnotTheory, Regina, KnotInfo, pyknotid or any other knot
program was read or copied; none is installed on the machine of the seed (checked 2026-12-01).

| Route | What | Where |
|---|---|---|
| O | Python integers: the definitions (state sum, Bareiss over `Z[t]`, descending skein recursion, elimination modulo p, handle reduction with the first-ending handle, the orientation and closure rules of the crate written again) | `tools/oracle/formulas.py`, the `o` column |
| S | A second method sharing no code with O: the Temperley-Lieb algebra of the braid word (bracket); the unreduced Burau matrix and sympy (Alexander); the Hecke algebra with the Ocneanu trace (HOMFLY-PT); a count of every colouring; the colouring matrix determinant; the last-starting handle and the faithful Artin action on the free group (word problem); the closure of the mirror word; the strand count (Seifert circles); the signs found again from the bare PD tuples. 1117 checks; the generator stops on any difference | the generator only |
| X | sympy 1.14.0: the determinant of the Alexander minor (berkowitz) and the rank over GF(p) (DomainMatrix); 425 rows. No knot library is installed, so the other functions have no route X; S and P take its place | the `x` column |
| P | Closed forms and identities: Jones and Alexander polynomials of the torus knots; HOMFLY-PT to Jones and to Conway for every row (245 generator checks); mirror, writhe and linking identities; braid relations | the generator and the test files |

Hard cases in the fixtures: the unknot code and four one-crossing kinks; split diagrams (two
trefoils, eight and nine Hopf links); links of 2, 3 and 4 components; a 64-crossing closure and a
65-crossing code (`InvalidInput:crossings`); refused codes of every kind (label out of range, a
label three times, labels not consecutive, not planar, no defined orientation); the crossing limits
of the bracket (25 crossings), Alexander and HOMFLY-PT (21); links for the knot-only functions;
primes 2 to 13 and 65521 (the `u128` overflow row: nine split Hopf links), refused p 0, 1, 4, 65537 and `u32::MAX`; braid words
with 16 strands and 64 letters, refused words (1 and 17 strands, letter 0, letter too large, 65
letters), a word whose reduced form has 66 letters (`NoValue`).

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. If a row cannot meet a
fixture row with a correct method, the author does not change the fixture and writes in the commit
message: the function, the fixture rows (case, inputs), the value found and the method used. The
owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | State |
|---|---|---|---|
| seed | Shared API, `diagram` (3 functions), `braids` (2), oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| KAUFFMAN-BRACKET-AND-JONES | `bracket`: 2 functions | - | done |
| ALEXANDER-AND-CONWAY | `alexander`: 3 functions | - | done |
| HOMFLY-PT-POLYNOMIAL | `homfly`: 1 function | - | done |
| DEHORNOY-HANDLE-REDUCTION | `dehornoy`: 4 functions | - | done |
| FOX-COLORINGS | `colorings`: 2 functions | - | done |
| MIRROR-SEIFERT-ALTERNATING | `moves`: 3 functions | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 20 functions, error details, generated header, C test, no_std static library, fixture replay through C, input checks, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN | done |
| PYTHON-1 to -4 | Private ctypes package, all public functions, exact fixture replay, thread checks, checked example and docs/python.md (not published; no wheel) | C-LIBRARY-1 to -7 | done |
| WASM-1 to -4 | WebAssembly module, private JavaScript wrapper and types, fixture replay, gate-checked Node example, docs/wasm.md | C-LIBRARY-1 to -7 | done |

Each function row edits only its own module file and spec file and creates its own test file, so
the six rows run in parallel with disjoint file sets. They call only the public API and the seed
functions.

## Not measured or not done in the seed

- The functions of the rows have no code yet; the seed tests prove that the fixtures are consistent
  and that the helper rejects wrong results (`tests/replay_guard.rs`), and that every PD field of
  the fixtures gets the verdict of the oracle from `PdCode::new` (`tests/fixtures.rs`).
- One random closure diagram (`rnd14`) was left out by the generator: it has a two-edge component
  with no under pass, so its bare PD code has no defined orientation (design point C2).
- No comparison with an outside knot program (none installed; SnapPy is GPL and not read).
- The no_std build for `thumbv7em-none-eabihf` is a gate step; `cargo test --no-default-features`
  runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. The bracket and HOMFLY-PT methods are exponential in the crossing count;
  their stub docs state the cost.
