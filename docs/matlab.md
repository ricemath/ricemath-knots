# MATLAB and Octave functions

## Status

The `ricemath.knots` functions are not published; no File Exchange upload or registry release exists. Octave 8 or newer is required. One MEX gateway calls the Rust C library. Binary packages require the same platform and Octave ABI as their MEX file.

## Build with Octave

From the repository root, build with the gate commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-knots-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_knots_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_knots_mex.mex
```

In Octave, use absolute paths; choose package output outside the checkout. The builder stages there, generates INDEX from `--list`, includes both licences (MIT also as COPYING), and removes staging on return or error.

```octave
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), fullfile(pwd(), 'target/matlab'), fullfile(pwd(), 'matlab/pkg'));
run('matlab/examples/example.m');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_knots_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-knots');
ricemath.knots.version()
```

Use `pkg unload ricemath-knots` and `pkg uninstall ricemath-knots` to unload and remove the package. Tests install in a separate process with temporary prefix, package list and configuration directory, then uninstall and clean up.

## Build with MATLAB

Build the static library above, create `target/matlab`, then run this Linux command in MATLAB (adapt link flags on other platforms). No MATLAB licence is available: the gate does not run MATLAB; `checkcode` remains an owner step (D54). The package builder uses Octave.

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', 'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', 'target/release/libricemath_knots_capi.a', '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_knots_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

## API

Prefix calls with `ricemath.knots.`. Numeric inputs are converted to double; numeric results and fields are double, including booleans 0/1. All quantities are dimensionless. `pd` is real n-by-4, at most 64 crossings; `zeros(0, 4)` is one unknot. Labels determine orientation ([C API](c-api.md)); pass returned `.crossings` to diagram calls. Braids have `strands` (2..16), real vector `letters` (at most 64, nonzero, absolute value below strands; empty allowed). Indices are zero-based. Integer arrays broadcast by equal element counts; the last nonscalar determines shape. Struct results need scalar parameters.

| C export | MATLAB call (prefix omitted) | Arguments | Results |
|---|---|---|---|
| `rm_knots_version` | `version()` | none | text |
| `rm_knots_alexander_polynomial` | `alexander_polynomial(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: struct low, len, coeffs. |
| `rm_knots_all_a_state_circles` | `all_a_state_circles(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: count, as double. |
| `rm_knots_all_b_state_circles` | `all_b_state_circles(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: count, as double. |
| `rm_knots_arf_invariant` | `arf_invariant(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: integer, as double. |
| `rm_knots_braid_closure` | `braid_closure(b)` | b: braid, struct strands, letters. | out: struct count, crossings, signs. |
| `rm_knots_braid_index_lower_bound` | `braid_index_lower_bound(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: count, as double. |
| `rm_knots_braids_equal` | `braids_equal(a, b)` | a: braid, struct strands, letters.; b: braid, struct strands, letters. | out: integer, as double. |
| `rm_knots_burau_matrix` | `burau_matrix(b)` | b: braid, struct strands, letters (real vector; empty allowed). | out: strands-squared column of structs low, len, coeffs. |
| `rm_knots_component_count` | `component_count(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: count, as double. |
| `rm_knots_conway_polynomial` | `conway_polynomial(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: struct low, len, coeffs. |
| `rm_knots_exponent_sum` | `exponent_sum(b)` | b: braid, struct strands, letters. | out: integer, as double. |
| `rm_knots_fox_coloring_count` | `fox_coloring_count(pd, p)` | pd: PD code, real n-by-4 matrix (no unit).; p: unsigned integer (no unit); arrays broadcast. | out_lo: unsigned integer, as double.; out_hi: unsigned integer, as double. |
| `rm_knots_fox_coloring_count_mod` | `fox_coloring_count_mod(pd, n)` | pd: PD code, real n-by-4 matrix (no unit).; n: unsigned integer (no unit); arrays broadcast. | out_lo: unsigned integer, as double.; out_hi: unsigned integer, as double. |
| `rm_knots_handle_reduce` | `handle_reduce(b)` | b: braid, struct strands, letters. | out: struct strands, len, letters. |
| `rm_knots_homfly_polynomial` | `homfly_polynomial(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: struct coeffs, 64-by-32. |
| `rm_knots_is_alternating` | `is_alternating(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: integer, as double. |
| `rm_knots_is_fox_colorable` | `is_fox_colorable(pd, n)` | pd: PD code, real n-by-4 matrix (no unit).; n: unsigned integer (no unit); arrays broadcast. | out: integer, as double. |
| `rm_knots_is_minus_adequate` | `is_minus_adequate(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: integer, as double. |
| `rm_knots_is_plus_adequate` | `is_plus_adequate(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: integer, as double. |
| `rm_knots_is_tricolorable` | `is_tricolorable(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: integer, as double. |
| `rm_knots_is_trivial_braid` | `is_trivial_braid(b)` | b: braid, struct strands, letters. | out: integer, as double. |
| `rm_knots_jones_polynomial` | `jones_polynomial(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: struct low, len, coeffs. |
| `rm_knots_kauffman_bracket` | `kauffman_bracket(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: struct low, len, coeffs. |
| `rm_knots_kink_count` | `kink_count(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: count, as double. |
| `rm_knots_knot_determinant` | `knot_determinant(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: unsigned integer, as double. |
| `rm_knots_linking_number` | `linking_number(pd, i, j)` | pd: PD code, real n-by-4 matrix (no unit).; i: zero-based index (no unit); arrays broadcast.; j: zero-based index (no unit); arrays broadcast. | out: integer, as double. |
| `rm_knots_mirror` | `mirror(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: struct count, crossings, signs. |
| `rm_knots_remove_kinks` | `remove_kinks(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: struct count, crossings, signs.; out_circles: count, as double. |
| `rm_knots_seifert_circle_count` | `seifert_circle_count(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: count, as double. |
| `rm_knots_sigma_compare` | `sigma_compare(a, b)` | a: braid, struct strands, letters.; b: braid, struct strands, letters. | out: integer, as double. |
| `rm_knots_writhe` | `writhe(pd)` | pd: PD code, real n-by-4 matrix (no unit). | out: integer, as double. |

Laurent `coeffs` is a column: entry k has exponent `low+k-1`; variables are A (bracket), s=t^(1/2) (Jones), t (Alexander/Burau), z (Conway). HOMFLY-PT `coeffs(v+33,z+13)` covers v=-32..31, z=-12..19. Burau entries form a row-major column. Diagram `crossings` is n-by-4 and `signs` n-by-1; braid `letters` is a column. Fox counts are `lo+2^64*hi`. Bracket/Jones allow 24 crossings; Alexander, Conway, determinant and HOMFLY-PT allow 20; knot-only calls reject links. Capacity and arithmetic overflow give `no_value`. Exponential algorithms have no execution-time guarantee.

`result = ricemath.knots.writhe(pd)` raises on failure; `[result, err] = ricemath.knots.writhe(pd)` returns empty `err` on success, empty results and copied error detail on failure. Existing two-result calls append `err`: `[lo, hi, err] = ricemath.knots.fox_coloring_count(pd, p)` and `[diagram, circles, err] = ricemath.knots.remove_kinks(pd)`. Omitting `err` preserves exceptions; `version` supports optional empty `err`. Identifiers are `ricemath:knots:` plus `invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error` or `unknown`. Gateway name/arity errors raise. The first failed array element empties all results; no error state persists.

Error fields: `code`, `kind`, `kind_name`, `position` (zero-based C argument, -1 if absent), `field`, `reason`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`. Full status is `kind+256*(position+1)` when an argument is identified. Presence bits 1,2,4,8,16 select the five numeric detail fields; current errors have zero bits and numeric payloads. Conversion failures also return detail.

## Bits

The core uses exact integers; binary64 boundary conversions can lose precision above 2^53, including coefficients, determinants and either Fox word. Combining words can lose further precision; arbitrary-precision output is unavailable. Fixture replay in `test_docs.m` compares `num2hex` bits after decoding native integer words and converting to double, with no tolerance. It checks full status and detail fields; the producer supplies no reason text. Named coverage assertions detect functions without rows or bindings (currently neither).

## Lint and tests

```sh
python3 -I tools/matlab/gen_mex.py --check
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-knots-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_KNOTS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
tools/gate.sh
```

The gate checks generation, installed miss_hit tools, strict GCC gateway lint and installed clang-tidy/cppcheck, builds the MEX, and runs every `matlab/tests/test_*.m` through `run_tests.m`. Tests cover shapes, errors, replay, example equality and package installation; Octave tests must finish within one minute. Exceptions use `% mh:ignore_style -- <reason>` or `%| pragma Justify(mh_metric, "<metric>", "<reason>");` on the smallest item. Change generated wrappers only through `tools/matlab/gen_mex.py`.

## Example

[example.m](../matlab/examples/example.m) closes a braid and calls other modules; `test_docs.m` compares its code and each output line with these blocks.

```matlab
% EXAMPLE Compute invariants and inspect a caller-owned error.
% Copyright (c) 2026 Kevin J. Rice
braid = struct('strands', 2, 'letters', [1 1 1]);
pd = ricemath.knots.braid_closure(braid);
fprintf('crossings: %.12g\n', pd.count);
fprintf('writhe: %.12g\n', ricemath.knots.writhe(pd.crossings));
fprintf('determinant: %.12g\n', ricemath.knots.knot_determinant(pd.crossings));
fprintf('tricolorable: %.12g\n', ricemath.knots.is_tricolorable(pd.crossings));
[unused, err] = ricemath.knots.linking_number(pd.crossings, 0, 1);
fprintf('linking: code=%.12g kind=%.12g position=%.12g field=%s\n', ...
        err.code, err.kind, err.position, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
crossings: 3
writhe: 3
determinant: 3
tricolorable: 1
linking: code=769 kind=1 position=2 field=j
```
