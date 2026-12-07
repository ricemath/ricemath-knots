# C library

`capi/` is a thin C layer over the Rust crate: it computes no invariant of its own.
Each successful result equals the corresponding Rust result. Results are exact
integers or integer polynomials, with checked arithmetic; there is no floating-point
or `f32` result form. The library has no state and allocates nothing. It is unpublished.

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-knots-capi
```

For a C99 program `prog.c`, link the static library on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_knots_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_knots_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

With the microcontroller target installed, build a `no_std` static library:

```sh
cargo rustc --release -p ricemath-knots-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The firmware links one Rust static library. Its panic handler loops forever.
The default host build catches unwinding panics and returns kind `panic`; an
aborting panic cannot be caught. The core functions report errors rather than panic.

Include `ricemath_knots.h`. The header is generated from `capi/src/lib.rs` by
`python3 -I tools/gen_capi.py`; the gate checks it with `--check`.
Do not edit the generated header. No extra C dependency is needed.

## Data layout and limits

These are C structs with fixed arrays, not pointers to arrays. Sizes are in bytes;
`capi/tests/smoke.c` checks them. `uint32_t` counts and lengths are independent of
pointer size; scalar component indices and component counts use `size_t`.

| Model struct | Size | Members and offsets |
|---|---:|---|
| `rm_knots_pd` | 324 | `uint32_t count` at 0; `uint8_t crossings[64][4]` at 4; `int8_t signs[64]` at 260 |
| `rm_knots_braid` | 72 | `uint32_t strands` at 0; `uint32_t len` at 4; `int8_t letters[64]` at 8 |
| `rm_knots_laurent` | 1032 | `int32_t low` at 0; `uint32_t len` at 4; `int64_t coeffs[128]` at 8 |
| `rm_knots_poly2` | 16384 | `int64_t coeffs[64][32]` at 0 |

For `rm_knots_pd`, `count = n` selects the first `n` crossings. A tuple
`[a,b,c,d]` lists edges counterclockwise from incoming under edge `a`; `c` is
outgoing under. These are the rules of `PdCode::new` in `src/pd.rs`:

- At most 64 crossings; each label in `1..=2n` occurs exactly twice.
- The rotation system is planar: faces equal `n + 2k` for `k` connected pieces.
- Each component has consecutive labels increasing cyclically along exactly one
  orientation, with every under pass going from `a` to `c`. A two-edge component
  without an under pass has no defined orientation and is rejected.
- The empty code is one unknot. Components are numbered from zero by smallest label.

`signs` is ignored on input and written on output only: +1 when the over strand
goes from `d` to `b`, otherwise -1. Unused output crossings and signs are zero.
A braid has 2 to 16 strands and at most 64 letters. Each used letter is a nonzero
signed generator index with absolute value below `strands`; unused output letters
are zero. A positive generator crosses over with the convention of `braid_closure`
in `src/braids.rs`. Closure requires every strand position to participate in a letter.

A Laurent polynomial has `len` consecutive coefficients: `coeffs[k]` multiplies
exponent `low + k` for `k < len`. Unused coefficients are zero. The zero polynomial
has `low = 0`, `len = 0`. Variables are specified in the function table below.
For `rm_knots_poly2`, `coeffs[a+32][b+12]` is the coefficient of `v^a z^b`:
`-32 <= a <= 31`, `-12 <= b <= 19`, with the z index varying fastest.
This struct occupies 16 KB: use static or heap storage on a small stack.

| Size/window constant | Value |
|---|---:|
| `RM_KNOTS_MAX_CROSSINGS` | 64 |
| `RM_KNOTS_MAX_LETTERS` | 64 |
| `RM_KNOTS_MAX_STRANDS` | 16 |
| `RM_KNOTS_LAURENT_TERMS` | 128 |
| `RM_KNOTS_POLY2_V_MIN`, `RM_KNOTS_POLY2_V_MAX` | -32, 31 |
| `RM_KNOTS_POLY2_Z_MIN`, `RM_KNOTS_POLY2_Z_MAX` | -12, 19 |

## Functions

All 31 functions of this section (20 in the table and 11 appended exports) return an `int32_t` status. Names have the prefix
`rm_knots_`. In this table `pd` is `const rm_knots_pd *`; `a` and `b` are
`const rm_knots_braid *`. Every row ends with the additional argument
`rm_knots_error_detail *detail`, which may be `NULL`. Output arguments are pointers.
All quantities are dimensionless; boolean outputs are `int32_t` 0 or 1.

| Rust module | C function suffix and arguments before detail | Result on success |
|---|---|---|
| diagram | `component_count(pd, size_t *out)` | Component count |
| diagram | `writhe(pd, int32_t *out)` | Signed crossing sum |
| diagram | `linking_number(pd, size_t i, size_t j, int32_t *out)` | Linking number of distinct components |
| braids | `braid_closure(b, rm_knots_pd *out)` | Oriented closure |
| braids | `exponent_sum(b, int32_t *out)` | Sum of letter signs |
| bracket | `kauffman_bracket(pd, rm_knots_laurent *out)` | Bracket in A, at most 24 crossings |
| bracket | `jones_polynomial(pd, rm_knots_laurent *out)` | Jones in s = t^(1/2), at most 24 crossings |
| alexander | `alexander_polynomial(pd, rm_knots_laurent *out)` | Symmetric Alexander in t, knots only, at most 20 crossings |
| alexander | `conway_polynomial(pd, rm_knots_laurent *out)` | Conway in z, knots only, at most 20 crossings |
| alexander | `knot_determinant(pd, uint64_t *out)` | Knot determinant, at most 20 crossings |
| homfly | `homfly_polynomial(pd, rm_knots_poly2 *out)` | HOMFLY-PT in v,z, at most 20 crossings |
| dehornoy | `handle_reduce(b, rm_knots_braid *out)` | Reduced word, at most 64 output letters |
| dehornoy | `is_trivial_braid(b, int32_t *out)` | Whether b is the identity |
| dehornoy | `braids_equal(a, b, int32_t *out)` | Whether a and b represent the same braid |
| dehornoy | `sigma_compare(a, b, int32_t *out)` | Dehornoy ordering: -1, 0, 1 |
| colorings | `fox_coloring_count(pd, uint32_t p, uint64_t *out_lo, uint64_t *out_hi)` | Count = out_lo + 2^64 * out_hi, for prime p below 2^16 |
| colorings | `is_tricolorable(pd, int32_t *out)` | Whether a nonconstant 3-colouring exists |
| moves | `mirror(pd, rm_knots_pd *out)` | Mirror diagram |
| moves | `seifert_circle_count(pd, size_t *out)` | Seifert circle count |
| moves | `is_alternating(pd, int32_t *out)` | Whether the diagram is alternating |

Appended exports: `arf_invariant(pd, int32_t *out)` returns the knot Arf invariant;
`fox_coloring_count_mod(pd, uint32_t n, uint64_t *out_lo, uint64_t *out_hi)`
counts colourings for composite moduli as well; `is_fox_colorable(pd, uint32_t n,
int32_t *out)` tests nonconstant colourability. `burau_matrix(b,
uint64_t *workspace, size_t capacity, rm_knots_laurent *out, size_t *written)` writes a row-major
matrix of `strands * strands` Laurent entries. Capacity counts entries, not bytes;
an undersized buffer reports invalid input at `out` and preserves all outputs.
Workspace holds 33280 writable uint64_t words, distinct from every other argument.
Further appended exports, each taking `pd` and writing to `out`:
`all_a_state_circles(pd, size_t *out)` and `all_b_state_circles(pd, size_t *out)` count the
circles of the extreme states; `is_plus_adequate(pd, int32_t *out)` and
`is_minus_adequate(pd, int32_t *out)` test adequacy; `braid_index_lower_bound(pd, size_t *out)`
gives the HOMFLY-PT lower bound of the braid index; `kink_count(pd, size_t *out)` counts the
Reidemeister I kinks; `remove_kinks(pd, rm_knots_pd *out, size_t *out_circles)` writes the diagram
without kinks and the count of dropped circles.
Each export ends with caller-owned `detail`, as above.

The five Dehornoy functions have a work capacity of 4096 letters. Polynomial
windows, integer overflow and work capacity can prevent a representable result.
Crossing limits bound inputs, not execution time: bracket and HOMFLY-PT are exponential.

## Status, outputs and threads

Status 0 is success. Otherwise it is `kind + 256 * (position + 1)`, with zero-based
position in the C declaration when the error identifies an argument, or `kind`
alone when it does not. A bad struct field counts as its struct argument.
`rm_knots_error_kind(code)` extracts the low byte. For a code with an argument,
`code / 256 - 1` gives its position; a kind-only code has no argument position.

| Kind | Constant | `rm_knots_error_kind_name(code)` |
|---:|---|---|
| 0 | `RM_KNOTS_OK` | `ok` |
| 1 | `RM_KNOTS_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_KNOTS_NO_VALUE` | `no_value` |
| 3 | `RM_KNOTS_NULL_POINTER` | `null_pointer` |
| 4 | `RM_KNOTS_PANIC` | `panic` |
| 5 | `RM_KNOTS_UNKNOWN_ERROR` | `unknown_error` |

Other low bytes have name `unknown`. These codes and names are stable for bindings
in .NET, Java, Perl and Ada. `rm_knots_version(void)` returns the core version.
It and `rm_knots_error_kind_name` return static NUL-terminated strings; do not free them.
These three helper functions take no detail argument.

Null input or result output pointers return a null-pointer status. Nonnull pointers
must be valid and aligned for the whole declared type; result outputs must be
writable and must not overlap inputs or other outputs. These validity and overlap
requirements are the caller's responsibility. On success all result outputs are
written; on error they are untouched. Struct conversion zeroes unused output entries.
The library stores no error state between calls. Calls may run concurrently with
shared immutable inputs, distinct outputs and one detail struct per call in progress.

## Caller-owned error detail

The optional last argument points to `rm_knots_error_detail`, a 208-byte struct.
`NULL` is allowed. Otherwise it must be aligned, writable, and must not overlap
any other argument. The whole detail is written once after panic handling:
all fields and bytes are zero on success, and error information replaces it on failure.

| Field | C type | Offset |
|---|---|---:|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the returned status. Numeric members are valid only when their
corresponding `set` bits are present: `RM_KNOTS_DETAIL_EXPECTED` (1),
`RM_KNOTS_DETAIL_FOUND` (2), `RM_KNOTS_DETAIL_INDEX` (4),
`RM_KNOTS_DETAIL_EXPECTED_VALUE` (8), `RM_KNOTS_DETAIL_FOUND_VALUE` (16).
No present error of this crate sets any bit: `set` and every numeric payload are 0.
The reserved double fields do not introduce floating-point invariant results.

`field` is the core name, such as `crossings`, `strands`, or `letters`; the status
code identifies the C argument containing it. `reason` is the core error text,
empty when none exists, or `the pointer is null` for a null pointer.
Both strings are NUL-terminated UTF-8, truncated at a character boundary to at most
31 and 127 bytes, respectively, with unused bytes zeroed. Use a separate struct
for each call in progress; there is no global last-error object.

## Example

The C99 program [capi/examples/example.c](../capi/examples/example.c) closes the
braid `{2, [1, 1, 1]}` and prints its crossings, signs and invariants. It also
checks a braid relation and reports an invalid component index with its field.
The gate compiles it against both libraries and compares both outputs with this block.

<!-- expected output of capi/examples/example.c -->
```text
closure: [4,2,5,1;1] [2,6,3,5;1] [6,4,1,3;1]
writhe: 3
Jones (s=t^(1/2)): low=2 coeffs=1,0,0,0,1,0,-1
Alexander (t): low=-1 coeffs=1,-1,1
determinant: 3
Fox p=3: lo=9 hi=0
trivial braid: 1
linking: code=769 kind=1 name=invalid_input position=2 field=j
```
