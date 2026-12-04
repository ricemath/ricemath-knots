# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows desktop only**. It is not signed and
not published. The add-in is never code-signed (owner decision D55); there is no
signing step or certificate placeholder in the build.

## Which route

Use the Office.js add-in where custom functions are supported on Excel for the
web, Mac and Windows. Use this XLL for Windows desktop without a web server;
its native calls are intended for faster calculation on large sheets. No speed
measurement is claimed. Both routes use the same names, `KNOTS.<ID>`: load only
one route at a time to avoid conflicting registrations.

## Functions

All arguments and results are dimensionless. `pd` is an n-by-4 numeric range of
PD edge labels, at most 64 crossings, with the orientation and planarity rules
in [the C guide](c-api.md#data-layout-and-limits). Each label is an integer in
1..128. The core empty diagram represents the unknot; the harness can pass a
zero-row range, but an empty worksheet cell is not that range.

`b`, `a` and `other` are rectangular numeric ranges flattened in row-major order:
first the strand count (2..16), then at most 64 signed generator indices.
There is no letter-count cell on input. A letter must be nonzero, with absolute
value less than the strand count. Closure requires each strand position to
participate. `n` is an integer modulus in 2..65535; `FOX_COLORING_COUNT` requires
it to be prime. `i` and `j` are distinct zero-based component indices.
All C function names in the table have the prefix `rm_knots_` shown explicitly.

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

Boolean results use the enum numbers 0 (false) and 1 (true). Arf is 0 or 1.
`SIGMA_COMPARE` returns -1 (less), 0 (equal), or 1 (greater) in Dehornoy order;
`BRAIDS_EQUAL` returns a boolean.

Results with multiple cells spill as a single row; keep the cells to the right
empty (older Excel versions may require an array formula).

- Laurent row: low exponent, coefficient count, then consecutive coefficients.
  Variables: Alexander and Burau use t, Conway uses z, bracket uses A, and Jones
  uses s = t^(1/2). The zero polynomial has low exponent and count both zero.
- Diagram row: crossing count n, then 4n edge labels in crossing order, then n
  signs (+1 or -1). `REMOVE_KINKS` appends the dropped-circle count. To reuse a
  diagram output as input, reshape only its labels into an n-by-4 range.
- Braid row: strand count, letter count, letters. Remove the letter-count cell
  to reuse it as a braid input.
- HOMFLY-PT row: nonzero term count, then triples (v exponent, z exponent,
  coefficient), in increasing v then z order.
- Burau matrix row: strand-count squared Laurent rows concatenated in matrix
  row-major order. Each entry's coefficient count determines the next offset.

Alexander, Conway, determinant and Arf require knots. Alexander, Conway,
determinant and HOMFLY-PT accept at most 20 crossings; bracket and Jones accept
at most 24. Other core capacities and overflow rules are in the C guide.
The Rust core computes exact integers; Excel receives IEEE-754 doubles, so
integers beyond 2^53 may be rounded, including coefficients and colour counts.

## Errors

`#NUM!` means invalid input or no representable core value: examples include a
wrong range shape, noninteger label, invalid diagram, bad modulus, crossing
limit or checked-arithmetic overflow. `#VALUE!` represents other C failures,
including null-pointer, panic and unknown-error kinds. No caller-owned error
detail is exposed in worksheet cells.

The C status kind enum is 0 success, 1 invalid input, 2 no value, 3 null pointer,
4 panic and 5 unknown error. The Excel error enum numbers are 36 (`#NUM!`) and
15 (`#VALUE!`); worksheet users see the error names.

## Build

Run from the repository root. The project gate is:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target, and Wine for the harness. Missing tools or targets
are reported as skipped; a green gate with skips does not prove the XLL works.
The gate's build commands are equivalent to:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-knots-capi
mkdir -p target/xll
```

It then links `excel-xll/src/xll.c` as a shared library against
`target/x86_64-pc-windows-gnu/release/libricemath_knots_capi.a`, using the native
libraries reported by `cargo rustc --print native-static-libs` (passed after
`--` as in the gate). The output is **`target/xll/ricemath_knots.xll`**.
`-static-libgcc` embeds GCC runtime support so Excel needs no GCC runtime DLL.
The same C library is linked into `target/xll/harness.exe`.

## Install and unblock (owner steps)

1. Copy `ricemath_knots.xll` to a trusted local folder and keep it there.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock**, and select **Apply** or **OK** before adding it to Excel. If the
   Unblock checkbox is absent, Windows has no download block to clear there.
3. In 64-bit Windows desktop Excel, open **File > Options > Add-ins**. Select
   **Excel Add-ins** in Manage, select **Go**, then **Browse** and select the XLL.
   Enable its checkbox and select **OK**.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. The XLL is
   never signed (D55). Follow the owner's trust policy; Unblock does not sign
   the binary or override an organization policy that forbids unsigned add-ins.
5. Load only this XLL or the Office.js route. Call a function such as
   `=KNOTS.WRITHE(A1:D3)` with a valid PD range.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own interface declarations,
written from the public reference, under the repository's MIT OR Apache-2.0
licence. No Microsoft Excel SDK file is in the tree or fetched by the build;
the ordinary mingw Windows headers provide Windows platform types only.
The declarations do not copy Microsoft SDK code. Compile-time size checks pin
64-bit pointers, the 32-byte `XLOPER12` layout and its tag offset at byte 24.
These checks pin the intended layout; the Wine harness mocks Excel's callback
and does not replace an installation check in actual Excel.

## Lint and tests

The gate uses C11, `-O2`, `-Icapi/include`, `-Iexcel-xll/src` and these GCC flags:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion
-Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

It runs clang-tidy with `excel-xll/.clang-tidy`, the mingw target and system
headers, and cppcheck with `--platform=win64`, C11, warning/style/performance/
portability checks and `--error-exitcode=1 --inline-suppr`. They check the XLL
and harness, including the documentation checker. Exceptions use
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`;
the repository baseline must not grow.

The harness exports a mock `MdCallBack12`, checks all registrations and exported
UDFs, and replays generated fixture results through the XLL and the C library.
Its documentation check (`excel-xll/tests/docs.c`) requires a function-table
row for each registered ID and compares the example below line by line,
reporting the first differing line. Run from the repository root, as the gate
does, so `docs/excel-xll.md` and the fixture paths resolve:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-knots-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_knots.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is isolated in `target/xll/wine`. The DLL overrides disable
`mscoree` and `mshtml`; the harness needs neither .NET nor a browser engine.

## Example

The harness constructs the closure of the two-strand braid with three positive
generators and passes its PD labels to three exported UDFs: writhe (diagram),
determinant (Alexander) and Seifert circle count (moves). It then passes a
three-column range to writhe to demonstrate `#NUM!`. Numeric results use
`%.12g` (12 significant digits). These four lines are checked exactly:

<!-- expected output of the XLL harness example -->
```text
KNOTS.WRITHE: 3
KNOTS.KNOT_DETERMINANT: 3
KNOTS.SEIFERT_CIRCLE_COUNT: 2
KNOTS.WRITHE (three columns): #NUM!
```
