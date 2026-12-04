# MATLAB and Octave functions

## Status

The `ricemath.knots` functions are not published. No File Exchange upload or
Octave registry release has been made. One MEX gateway calls the C library;
the Rust core computes the invariants. Octave 8 or newer is required.
The binary package is specific to the platform and Octave ABI of its MEX file.

## Build with Octave

From the repository root, use the gate commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-knots-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_knots_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_knots_mex.mex
```

In Octave, use absolute paths so scripts and package installation can change
the working directory without losing the functions:

```octave
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'), fullfile(pwd(), 'matlab/pkg'));
run('matlab/examples/example.m');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_knots_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-knots');
ricemath.knots.version()
```

Choose a package output directory outside the checkout. `build_pkg` stages
only under that directory, includes both licence files and a generated INDEX,
and removes staging on return or error. `COPYING` contains the MIT text;
the package offers MIT OR Apache-2.0. `pkg unload ricemath-knots` removes
functions from the path; `pkg uninstall ricemath-knots` removes installation.
The package test uses a separate Octave process with a temporary prefix,
package list and configuration directory, then uninstalls and removes it.

## Build with MATLAB

Build the C static library first, then run this Linux command from MATLAB:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'CFLAGS=$CFLAGS -std=c99', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_knots_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_knots_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

MATLAB is not run by the gate: no MATLAB licence is available. `checkcode`
is an owner step (D54). Adapt system link flags for other platforms.
The package builder and package manager are Octave tools.

## API

Prefix every call with `ricemath.knots.`. Numeric inputs are converted to
`double`; all numeric results and fields are double, including booleans 0/1.
All quantities are dimensionless. `pd` is a real n-by-4 matrix, at most 64
crossings. `zeros(0, 4)` is one unknot. Labels determine orientation; see
[c-api.md](c-api.md). Pass `.crossings` from a returned diagram into calls.
Braids are structs with `strands` (2 through 16) and a real vector `letters`
(at most 64 generators; `1 <= abs(letter) < strands`; empty allowed).
Indices `i` and `j` are zero-based. Integer parameters broadcast against
arrays with equal element counts; the last nonscalar argument gives the
output shape. Struct outputs require scalar parameters.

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

Laurent `coeffs` is a column; coefficient k (one-based) has exponent
`low + k - 1`. Variables: A for bracket, s = t^(1/2) for Jones, t for
Alexander and Burau, z for Conway. HOMFLY-PT `coeffs(v+33,z+13)` uses
v in -32..31 and z in -12..19. Burau is a column of Laurent structs in
row-major matrix order. Diagram `crossings` is n-by-4, `signs` is n-by-1;
braid `letters` is a column. Fox counts have two outputs, `lo + 2^64 * hi`.
Bracket/Jones accept at most 24 crossings; Alexander, Conway, determinant
and HOMFLY-PT at most 20. Knot-only functions reject links. Arithmetic and
capacity overflow report `no_value`. Bracket and HOMFLY-PT are exponential;
input limits do not guarantee execution time.

### Two output forms and identifiers

`result = ricemath.knots.writhe(pd)` raises on error.
`[result, err] = ricemath.knots.writhe(pd)` returns an empty error on success;
on failure results are empty and `err` contains copied C status and detail.
Existing two-result calls keep both results and append the error output:
`[lo, hi, err] = ricemath.knots.fox_coloring_count(pd, p)` and
`[diagram, circles, err] = ricemath.knots.remove_kinks(pd)`.
Omitting the last error output preserves exception behavior.
`version` also accepts an optional empty error output.

Identifiers have prefix `ricemath:knots:` and suffix `invalid_input`,
`no_value`, `null_pointer`, `panic`, `unknown_error` or `unknown`.
The gateway returns details; wrappers raise when the error output is omitted.
Invalid gateway command names or arity remain programming errors.
For array calls the first failed element empties all result outputs.

The error struct has `code` (full C status), `kind` (low byte), `kind_name`,
`position` (zero-based C argument index, -1 if absent), `field`, `reason`,
`set`, `expected`, `found`, `index`, `expected_value` and `found_value`.
Status is `kind + 256 * (position + 1)` when an argument is identified.
Presence bits 1, 2, 4, 8, 16 select those five numeric detail fields.
Current errors set no presence bits and numeric details are zero.
Conversion failures return an error struct too. No error state persists.

## Bits

The core computes exact integers. The MEX boundary converts them to binary64
doubles: integers above 2^53 can lose precision, including coefficients,
determinants and each Fox word. Combining Fox words can lose more precision.
There is no arbitrary-precision integer output form.
`test_replay.m` replays every native producer row and compares double bits
with `num2hex`, without tolerance. It decodes raw integer coefficient/count
words and converts expected integers to double as the gateway does.
It checks full status, detail field and current zero numeric payloads.
The producer does not supply reason text. A named coverage assertion detects
functions without rows or bindings; both lists are currently empty.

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

The gate checks generation, installed miss_hit tools, strict GCC gateway
lint and installed clang-tidy/cppcheck, builds the MEX and runs every
`matlab/tests/test_*.m` file through `run_tests.m`. Tests cover error forms,
shapes, fixture replay, example equality and isolated package installation.
Octave tests must finish in under one minute. An exception uses
`% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` on the smallest item.
Generated wrappers are changed only through `tools/matlab/gen_mex.py`.

## Example

[example.m](../matlab/examples/example.m) closes a braid, calls three other
modules and checks an error. `test_docs.m` compares the script and every
output line with these blocks.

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
