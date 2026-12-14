# Excel XLL

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/under-construction.md#vb)

## Status

For **64-bit Excel for Windows desktop only**; not signed and not published. The XLL is never code-signed (owner decision D55). The build has no signing step or certificate placeholder.

## Which route

Read the [main Excel page](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) for every function, input limits, examples and the Office add-in choice.

Use the Office.js add-in where custom functions are supported on web, Mac and Windows. This XLL runs on Windows desktop without a web server; native calls are intended for faster calculation on large sheets, but speed has not been measured. Both routes register `KNOTS.<ID>`: load only one route.

## Functions

All arguments and results are dimensionless. `pd` is an n-by-4 numeric range of PD edge labels (integers in 1..128), with at most 64 crossings. See [the main Excel page](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md#functions) for orientation and planarity rules. The core empty diagram is the unknot; the harness can pass a zero-row range, but an empty worksheet cell is not that range.

`b`, `a` and `other` are numeric ranges flattened row-major: strand count (2..16), then at most 64 signed generator indices, with no letter-count cell. Letters are nonzero with absolute value below the strand count; closure requires every strand position to participate. `n` is an integer modulus in 2..65535 (prime for `FOX_COLORING_COUNT`). `i` and `j` are distinct zero-based component indices.

| Excel name | Arguments (all dimensionless) | C function | Result |
|---|---|---|---|
| `KNOTS.ALEXANDER_POLYNOMIAL` | `pd` | `rm_knots_alexander_polynomial` | Laurent row |
| `KNOTS.CONWAY_POLYNOMIAL` | `pd` | `rm_knots_conway_polynomial` | Laurent row |
| `KNOTS.KNOT_DETERMINANT` | `pd` | `rm_knots_knot_determinant` | Integer |
| `KNOTS.ARF_INVARIANT` | `pd` | `rm_knots_arf_invariant` | Integer or boolean |
| `KNOTS.BRAID_CLOSURE` | `b` | `rm_knots_braid_closure` | Diagram row |
| `KNOTS.EXPONENT_SUM` | `b` | `rm_knots_exponent_sum` | Integer or boolean |
| `KNOTS.FOX_COLORING_COUNT` | `pd, n` | `rm_knots_fox_coloring_count` | Colour count |
| `KNOTS.IS_TRICOLORABLE` | `pd` | `rm_knots_is_tricolorable` | Integer or boolean |
| `KNOTS.FOX_COLORING_COUNT_MOD` | `pd, n` | `rm_knots_fox_coloring_count_mod` | Colour count |
| `KNOTS.IS_FOX_COLORABLE` | `pd, n` | `rm_knots_is_fox_colorable` | Boolean |
| `KNOTS.HANDLE_REDUCE` | `b` | `rm_knots_handle_reduce` | Braid row |
| `KNOTS.IS_TRIVIAL_BRAID` | `b` | `rm_knots_is_trivial_braid` | Integer or boolean |
| `KNOTS.BRAIDS_EQUAL` | `a, other` | `rm_knots_braids_equal` | Boolean or ordering |
| `KNOTS.SIGMA_COMPARE` | `a, other` | `rm_knots_sigma_compare` | Boolean or ordering |
| `KNOTS.BURAU_MATRIX` | `b` | `rm_knots_burau_matrix` | Burau matrix row |
| `KNOTS.COMPONENT_COUNT` | `pd` | `rm_knots_component_count` | Count |
| `KNOTS.WRITHE` | `pd` | `rm_knots_writhe` | Integer or boolean |
| `KNOTS.LINKING_NUMBER` | `pd, i, j` | `rm_knots_linking_number` | Linking number |
| `KNOTS.KAUFFMAN_BRACKET` | `pd` | `rm_knots_kauffman_bracket` | Laurent row |
| `KNOTS.JONES_POLYNOMIAL` | `pd` | `rm_knots_jones_polynomial` | Laurent row |
| `KNOTS.ALL_A_STATE_CIRCLES` | `pd` | `rm_knots_all_a_state_circles` | Count |
| `KNOTS.ALL_B_STATE_CIRCLES` | `pd` | `rm_knots_all_b_state_circles` | Count |
| `KNOTS.IS_PLUS_ADEQUATE` | `pd` | `rm_knots_is_plus_adequate` | Integer or boolean |
| `KNOTS.IS_MINUS_ADEQUATE` | `pd` | `rm_knots_is_minus_adequate` | Integer or boolean |
| `KNOTS.HOMFLY_POLYNOMIAL` | `pd` | `rm_knots_homfly_polynomial` | HOMFLY-PT row |
| `KNOTS.BRAID_INDEX_LOWER_BOUND` | `pd` | `rm_knots_braid_index_lower_bound` | Count |
| `KNOTS.MIRROR` | `pd` | `rm_knots_mirror` | Diagram row |
| `KNOTS.SEIFERT_CIRCLE_COUNT` | `pd` | `rm_knots_seifert_circle_count` | Count |
| `KNOTS.IS_ALTERNATING` | `pd` | `rm_knots_is_alternating` | Integer or boolean |
| `KNOTS.KINK_COUNT` | `pd` | `rm_knots_kink_count` | Count |
| `KNOTS.REMOVE_KINKS` | `pd` | `rm_knots_remove_kinks` | Diagram row and dropped circles |


Boolean enum numbers are 0 (false) and 1 (true); Arf is 0 or 1. `SIGMA_COMPARE` returns -1 (less), 0 (equal), or 1 (greater); `BRAIDS_EQUAL` returns a boolean.

Multiple-cell results spill as one row: leave cells to the right empty. Older Excel versions may require an array formula.

- Laurent row: low exponent, coefficient count, consecutive coefficients. Variables: Alexander and Burau use t, Conway z, bracket A, Jones s = t^(1/2). Zero has low exponent and count both zero.
- Diagram row: crossing count n, 4n edge labels, then n signs (+1 or -1). `REMOVE_KINKS` appends dropped-circle count. Reshape only the labels to n-by-4 to reuse as input.
- Braid row: strand count, letter count, letters. Remove the letter-count cell to reuse as input.
- HOMFLY-PT row: nonzero term count, then (v exponent, z exponent, coefficient) triples in increasing v then z order.
- Burau matrix row: strand-count squared Laurent rows concatenated row-major. Each coefficient count determines the next offset.

Alexander, Conway, determinant and Arf require knots. Alexander, Conway, determinant and HOMFLY-PT accept at most 20 crossings; bracket and Jones at most 24. See the C guide for other capacities and overflow rules. The Rust core computes exact integers, but Excel doubles may round integers beyond 2^53, including coefficients and colour counts.

## Errors

`#NUM!` means invalid input or no representable core value: wrong range shape, noninteger label, invalid diagram, bad modulus, crossing limit or checked-arithmetic overflow. `#VALUE!` means other C failures, including null pointer, panic and unknown error. Worksheet cells expose no C error detail.

C status kind enum: 0 success, 1 invalid input, 2 no value, 3 null pointer, 4 panic, 5 unknown error. Excel error enum: 36 (`#NUM!`), 15 (`#VALUE!`).

## Build

Run the project gate from the repository root:

`nice -n 10 tools/gate.sh`.
XLL steps require mingw-w64 (`x86_64-w64-mingw32-gcc`), Rust target `x86_64-pc-windows-gnu`, and Wine for the harness. Missing tools or targets produce skips; a green gate with skips does not validate the XLL. The gate builds with:

`cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-knots-capi`, then `mkdir -p target/xll`.
It links `excel-xll/src/xll.c` as a shared library against `target/x86_64-pc-windows-gnu/release/libricemath_knots_capi.a` and native libraries from `cargo rustc --print native-static-libs` (after `--` as in the gate). Output: **`target/xll/ricemath_knots.xll`**. `-static-libgcc` embeds GCC runtime support. The C library also links into `target/xll/harness.exe`.

## Install and unblock (owner steps)

1. Copy `ricemath_knots.xll` to a trusted local folder and keep it there.
2. For a download, right-click the XLL, select **Properties**, tick **Unblock**, then **Apply** or **OK** before adding it. If Unblock is absent, Windows has no download block to clear there.
3. In 64-bit Windows desktop Excel, open **File > Options > Add-ins**, select **Excel Add-ins** under Manage, then **Go > Browse**. Select the XLL, enable its checkbox and select **OK**.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. The XLL is never signed (D55). Follow the owner's trust policy: Unblock does not sign the binary or override organization policy.
5. Load only this XLL or the Office.js route. For a valid PD range, try `=KNOTS.WRITHE(A1:D3)`.

## Technical notes

### The declarations

`excel-xll/src/xll_abi.h` contains this project's own declarations, written from the public reference under MIT OR Apache-2.0. No Microsoft SDK file is in the tree or fetched by the build; mingw Windows headers supply platform types only. No Microsoft SDK code is copied. Compile-time size checks pin 64-bit pointers, the 32-byte `XLOPER12` layout and its tag offset at byte 24. The Wine callback mock does not replace an installation check in actual Excel.

### Lint and tests

The gate uses C11, `-O2`, `-Icapi/include`, `-Iexcel-xll/src` and GCC flags:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

clang-tidy uses `excel-xll/.clang-tidy`, the mingw target and system headers. cppcheck uses `--platform=win64`, C11, warning/style/performance/portability checks and `--error-exitcode=1 --inline-suppr`. Both check the XLL and harness, including the documentation checker. Exceptions use `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`; the repository baseline must not grow.

The harness mocks `MdCallBack12`, checks registrations and exports, and replays generated fixtures through the XLL and C library. `excel-xll/tests/docs.c` requires one function-table row per registered ID and compares the example line by line, printing the first difference. Run from the repository root so document and fixture paths resolve:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-knots-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_knots.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated Wine prefix is `target/xll/wine`. DLL overrides disable `mscoree` and `mshtml`; neither .NET nor a browser engine is needed.

## Example

The harness closes the two-strand braid with three positive generators and passes its PD labels to exported UDFs from diagram (writhe), Alexander (determinant) and moves (Seifert circles). A three-column range demonstrates `#NUM!`. Numeric results use `%.12g` (12 significant digits). These lines are checked exactly:

<!-- expected output of the XLL harness example -->
```text
KNOTS.WRITHE: 3
KNOTS.KNOT_DETERMINANT: 3
KNOTS.SEIFERT_CIRCLE_COUNT: 2
KNOTS.WRITHE (three columns): #NUM!
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.
