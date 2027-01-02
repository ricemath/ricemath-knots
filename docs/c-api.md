# ricemath-knots C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-knots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-knots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-knots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-knots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-knots/blob/main/blood/README.md)

## In plain words
This library tells you facts about [knots](https://en.wikipedia.org/wiki/Knot_theory) and [braids](https://en.wikipedia.org/wiki/Braid_group). You give it a flat drawing of a knot as a list of crossings, and it gives back exact whole numbers and [polynomials](https://en.wikipedia.org/wiki/Polynomial) that tell one knot from another.

**What you can do with it:**

- Count the separate loops of a drawing and its twist: [rm_knots_component_count](#component_count), [rm_knots_writhe](#writhe) and [rm_knots_linking_number](#linking_number).
- Turn a braid into the drawing of its closed loop with [rm_knots_braid_closure](#braid_closure), then ask the questions below about it.
- Tell two knots apart with a knot [invariant](https://en.wikipedia.org/wiki/Knot_invariant): [rm_knots_alexander_polynomial](#alexander_polynomial), [rm_knots_jones_polynomial](#jones_polynomial), [rm_knots_homfly_polynomial](#homfly_polynomial) or [rm_knots_knot_determinant](#knot_determinant).
- Prove that a loop is really knotted, with the colouring tests [rm_knots_is_tricolorable](#is_tricolorable) and [rm_knots_fox_coloring_count](#fox_coloring_count).
- Check if two <abbr title="A list of numbers. Each number says which two neighbouring strands cross, and in which way.">braid words</abbr> give the same braid, and sort braids: [rm_knots_braids_equal](#braids_equal), [rm_knots_handle_reduce](#handle_reduce) and [rm_knots_sigma_compare](#sigma_compare).
- Make a drawing simpler or flip it: [rm_knots_remove_kinks](#remove_kinks) and [rm_knots_mirror](#mirror).
- Find the least number of strands that a braid for the knot needs: [rm_knots_braid_index_lower_bound](#braid_index_lower_bound).

**Who uses it:**

- Students and researchers in [knot theory](https://en.wikipedia.org/wiki/Knot_theory) who want exact numbers to check a calculation or a conjecture.
- Scientists who study [knotted molecules](https://en.wikipedia.org/wiki/Molecular_knot), such as loops of DNA: they describe a loop by its drawing and test if it is knotted.
- Software authors who need a small, exact knot tool for a program. The library has no dependency, makes no memory allocation and works without the Rust standard library.
- Teachers who want a worked trefoil, figure-eight or Hopf link example with true numbers.

**Main topics:**

- [Knot theory](https://en.wikipedia.org/wiki/Knot_theory): the study of closed loops of string in space, and of how to tell two loops apart.
- [Links](https://en.wikipedia.org/wiki/Link_%28knot_theory%29): several loops that may be tangled together. The Hopf link is the simplest.
- [Knot invariants](https://en.wikipedia.org/wiki/Knot_invariant): numbers or formulas that stay the same when you move the string without a cut.
- [Alexander polynomial](https://en.wikipedia.org/wiki/Alexander_polynomial) and Conway polynomial: the oldest knot polynomial, and the same formula in another letter.
- [Jones polynomial](https://en.wikipedia.org/wiki/Jones_polynomial) and [Kauffman bracket](https://en.wikipedia.org/wiki/Bracket_polynomial): a polynomial from a sum over all ways to cut each crossing.
- [HOMFLY-PT polynomial](https://en.wikipedia.org/wiki/HOMFLY_polynomial): a polynomial in two letters that holds more than the two above.
- [Braid groups](https://en.wikipedia.org/wiki/Braid_group): strands that go up and cross, with the [Dehornoy order](https://en.wikipedia.org/wiki/Dehornoy_order) and the [Burau representation](https://en.wikipedia.org/wiki/Burau_representation).
- [Fox colourings](https://en.wikipedia.org/wiki/Fox_n-coloring): numbers on the arcs of a drawing that obey one rule at each crossing.
- [Seifert circles](https://en.wikipedia.org/wiki/Seifert_surface) and the [writhe](https://en.wikipedia.org/wiki/Writhe): what you read from the direction and the signs of the crossings.
- [Reidemeister moves](https://en.wikipedia.org/wiki/Reidemeister_move) and [alternating knots](https://en.wikipedia.org/wiki/Alternating_knot): the moves that change a drawing and not the knot, and the knots with an over-under-over-under drawing.

**A small example.** The list of crossings `[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]` is a drawing of a trefoil (the simplest knot, with three crossings). For this drawing the library gives:

- `rm_knots_writhe`: 3.
- `rm_knots_knot_determinant`: 3.
- `rm_knots_alexander_polynomial`: `t^-1 - 1 + t`, stored as the coefficients 1, -1, 1.

The plain loop (the unknot) has Alexander polynomial 1. So this loop is knotted.

## Install

The C library is in this repository only. It is in no package registry. Build it from a checkout:

```sh
cargo build --release -p ricemath-knots-capi
```

- You need a Rust toolchain and a C99 compiler. Linux is the tested platform.
- The build makes `target/release/libricemath_knots_capi.a` (static) and a shared library in the same folder.
- The header `capi/include/ricemath_knots.h` also works in C++: it has `extern "C"` guards.
- Add the line `#include "ricemath_knots.h"` to your program.

Link the static library on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_knots_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_knots_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names itself by its install name (macOS) or its SONAME (Linux), not by the build folder. A program finds it through the folder that you give to the linker (an rpath), or through a standard folder of the system.

## Quick start

This complete program closes a braid and prints its crossings and invariants. The file is `capi/examples/example.c`.

```c
/* C99 example: close a braid and compute exact invariants. */
#include "ricemath_knots.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static void require_success(int32_t code)
{
    if (code != RM_KNOTS_OK) { exit(EXIT_FAILURE); }
}
static void polynomial(const char *name, const rm_knots_laurent *p)
{
    (void)printf("%s: low=%" PRId32 " coeffs=", name, p->low);
    for (uint32_t k = 0; k < p->len; ++k) {
        (void)printf("%s%" PRId64, k == 0 ? "" : ",", p->coeffs[k]);
    }
    (void)putchar('\n');
}
int main(void)
{
    const rm_knots_braid b = {2, 3, {1, 1, 1}};
    const rm_knots_braid identity = {3, 6, {1, 2, 1, -2, -1, -2}};
    rm_knots_pd t = {0};
    rm_knots_laurent p = {0};
    rm_knots_error_detail detail = {0};
    int32_t v = 0;
    uint64_t determinant = 0;
    uint64_t lo = 0;
    uint64_t hi = 0;
    require_success(rm_knots_braid_closure(&b, &t, NULL));
    (void)printf("closure:");
    for (uint32_t k = 0; k < t.count; ++k) {
        (void)printf(" [%u,%u,%u,%u;%d]", (unsigned)t.crossings[k][0],
            (unsigned)t.crossings[k][1], (unsigned)t.crossings[k][2],
            (unsigned)t.crossings[k][3], (int)t.signs[k]);
    }
    (void)putchar('\n');
    require_success(rm_knots_writhe(&t, &v, NULL));
    (void)printf("writhe: %" PRId32 "\n", v);
    require_success(rm_knots_jones_polynomial(&t, &p, NULL));
    polynomial("Jones (s=t^(1/2))", &p);
    require_success(rm_knots_alexander_polynomial(&t, &p, NULL));
    polynomial("Alexander (t)", &p);
    require_success(rm_knots_knot_determinant(&t, &determinant, NULL));
    (void)printf("determinant: %" PRIu64 "\n", determinant);
    require_success(rm_knots_fox_coloring_count(&t, 3, &lo, &hi, NULL));
    (void)printf("Fox p=3: lo=%" PRIu64 " hi=%" PRIu64 "\n", lo, hi);
    require_success(rm_knots_is_trivial_braid(&identity, &v, NULL));
    (void)printf("trivial braid: %" PRId32 "\n", v);
    const int32_t code = rm_knots_linking_number(&t, 0, 1, &v, &detail);
    (void)printf("linking: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32 " field=%s\n",
        code, rm_knots_error_kind(code), rm_knots_error_kind_name(code), code / 256 - 1, detail.field);
    return EXIT_SUCCESS;
}
```

It prints:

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

This complete program shows an error. The file is `capi/examples/quick_error.c`. A PD code with one crossing must use the labels 1 and 2, so the call fails:

```c
/* C99 example: report an invalid input with its status, position and detail. */
#include "ricemath_knots.h"
#include <stdio.h>

int main(void)
{
    rm_knots_pd bad = {1, {{1, 2, 3, 4}}, {0}};
    rm_knots_error_detail detail = {0};
    int32_t writhe = 0;
    int32_t code = rm_knots_writhe(&bad, &writhe, &detail);
    if (code == RM_KNOTS_OK) {
        (void)printf("writhe: %d\n", writhe);
        return 0;
    }
    (void)printf("code=%d kind=%s position=%d\n", code, rm_knots_error_kind_name(code), code / 256 - 1);
    (void)printf("field=%s reason=%s\n", detail.field, detail.reason);
    return 1;
}
```

It prints:

<!-- expected output of capi/examples/quick_error.c -->
```text
code=257 kind=invalid_input position=0
field=crossings reason=a label is outside 1..=2n
```

## Functions

All 31 functions return an `int32_t` status and end with the argument `rm_knots_error_detail *detail`, which may be `NULL`. Each name links to its section. All quantities are dimensionless. A boolean output is an `int32_t` that is 0 or 1. The Laurent variable is named in the plain words of each function.

| Function | Result |
| --- | --- |
| [`rm_knots_component_count`](#component_count) | Count the components. |
| [`rm_knots_writhe`](#writhe) | The writhe: the sum of the crossing signs. |
| [`rm_knots_linking_number`](#linking_number) | The linking number of two components. |
| [`rm_knots_seifert_circle_count`](#seifert_circle_count) | Count the Seifert circles. |
| [`rm_knots_braid_closure`](#braid_closure) | Close the braid. |
| [`rm_knots_exponent_sum`](#exponent_sum) | Sum the braid exponents. |
| [`rm_knots_handle_reduce`](#handle_reduce) | Handle-reduced braid; at most `MAX_WORK_LETTERS` work letters and `MAX_LETTERS` output letters. |
| [`rm_knots_is_trivial_braid`](#is_trivial_braid) | Test braid identity; at most `MAX_WORK_LETTERS` work letters. |
| [`rm_knots_braids_equal`](#braids_equal) | Test braid equality; at most `MAX_WORK_LETTERS` work letters. |
| [`rm_knots_sigma_compare`](#sigma_compare) | Dehornoy order as -1, 0, 1; at most `MAX_WORK_LETTERS` work letters. |
| [`rm_knots_burau_matrix`](#burau_matrix) | All outputs, workspace and detail are distinct from each other and the input. |
| [`rm_knots_alexander_polynomial`](#alexander_polynomial) | Alexander polynomial in t; knots up to `MAX_ALEXANDER_CROSSINGS` crossings. |
| [`rm_knots_conway_polynomial`](#conway_polynomial) | Conway polynomial in z; knots up to `MAX_ALEXANDER_CROSSINGS` crossings. |
| [`rm_knots_knot_determinant`](#knot_determinant) | Knot determinant; knots up to `MAX_ALEXANDER_CROSSINGS` crossings. |
| [`rm_knots_arf_invariant`](#arf_invariant) | Arf invariant of a knot. |
| [`rm_knots_kauffman_bracket`](#kauffman_bracket) | Kauffman bracket in A; up to `MAX_BRACKET_CROSSINGS` crossings. |
| [`rm_knots_jones_polynomial`](#jones_polynomial) | Jones polynomial in t^(1/2); up to `MAX_BRACKET_CROSSINGS` crossings. |
| [`rm_knots_homfly_polynomial`](#homfly_polynomial) | HOMFLY-PT polynomial in v and z; up to `MAX_HOMFLY_CROSSINGS` crossings. |
| [`rm_knots_braid_index_lower_bound`](#braid_index_lower_bound) | Lower bound of the braid index; up to `MAX_HOMFLY_CROSSINGS` crossings. |
| [`rm_knots_is_alternating`](#is_alternating) | Test whether the diagram is alternating. |
| [`rm_knots_kink_count`](#kink_count) | Count the Reidemeister I kinks. |
| [`rm_knots_remove_kinks`](#remove_kinks) | Pointers are null or aligned and valid; outputs and detail are writable and distinct. |
| [`rm_knots_mirror`](#mirror) | Mirror the diagram. |
| [`rm_knots_is_plus_adequate`](#is_plus_adequate) | Test plus-adequacy of the diagram. |
| [`rm_knots_is_minus_adequate`](#is_minus_adequate) | Test minus-adequacy of the diagram. |
| [`rm_knots_all_a_state_circles`](#all_a_state_circles) | Circles of the all-A state. |
| [`rm_knots_all_b_state_circles`](#all_b_state_circles) | Circles of the all-B state. |
| [`rm_knots_fox_coloring_count`](#fox_coloring_count) | Fox colourings modulo prime p below 2^16, split into low and high 64 bits; up to `MAX_CROSSINGS` crossings. |
| [`rm_knots_fox_coloring_count_mod`](#fox_coloring_count_mod) | Pointers are null or aligned and valid; outputs and detail are writable and distinct. |
| [`rm_knots_is_fox_colorable`](#is_fox_colorable) | Pointers are null or aligned and valid; outputs and detail are writable and distinct. |
| [`rm_knots_is_tricolorable`](#is_tricolorable) | Test nonconstant 3-colourability; up to `MAX_CROSSINGS` crossings. |

Three helper functions take no detail argument: `rm_knots_error_kind`, `rm_knots_error_kind_name` and `rm_knots_version`. See Errors.

### Set-up for the examples

Each example below is the body of `main` after this block, followed by `return 0;` and `}`. The block holds the includes, the function `check`, the printing helpers and the diagrams that `in` holds. It is taken from `capi/examples/functions.c`.

<!-- set-up of the examples of this page -->
```c
#include "ricemath_knots.h"
#include <stdio.h>
#include <stdlib.h>

struct inputs {
    rm_knots_braid b3;
    rm_knots_braid b1;
    rm_knots_braid b2;
    rm_knots_braid empty3;
    rm_knots_braid longword;
    rm_knots_pd trefoil;
    rm_knots_pd hopf;
    rm_knots_pd kink;
};

/* Stop the program when a call does not return status 0. */
static void check(int32_t code)
{
    if (code != RM_KNOTS_OK) {
        (void)puts("call failed");
        exit(EXIT_FAILURE);
    }
}
static void show_laurent(const rm_knots_laurent *p)
{
    (void)printf("low=%d coeffs=", p->low);
    for (uint32_t k = 0; k < p->len; ++k) {
        (void)printf("%s%lld", k == 0 ? "" : ",", (long long)p->coeffs[k]);
    }
    (void)putchar('\n');
}
static void show_pd(const rm_knots_pd *d)
{
    if (d->count == 0) {
        (void)puts("(no crossings)");
        return;
    }
    for (uint32_t k = 0; k < d->count; ++k) {
        (void)printf("%s[%u,%u,%u,%u;%d]", k == 0 ? "" : " ", (unsigned)d->crossings[k][0],
            (unsigned)d->crossings[k][1], (unsigned)d->crossings[k][2], (unsigned)d->crossings[k][3],
            (int)d->signs[k]);
    }
    (void)putchar('\n');
}
static void show_braid(const rm_knots_braid *b)
{
    (void)printf("strands=%u letters=", (unsigned)b->strands);
    for (uint32_t k = 0; k < b->len; ++k) {
        (void)printf("%s%d", k == 0 ? "" : ",", (int)b->letters[k]);
    }
    (void)putchar('\n');
}
static void show_poly2(const rm_knots_poly2 *p)
{
    for (int a = 0; a < 64; ++a) {
        for (int b = 0; b < 32; ++b) {
            if (p->coeffs[a][b] != 0) {
                (void)printf("v^%d z^%d: %lld\n", a - 32, b - 12, (long long)p->coeffs[a][b]);
            }
        }
    }
}

int main(void)
{
    struct inputs value = {{2, 3, {1, 1, 1}}, {2, 1, {1}}, {2, 2, {1, 1}}, {3, 0, {0}}, {3, 6, {1, 2, 1, -2, -1, -2}},
        {0, {{0}}, {0}}, {0, {{0}}, {0}}, {0, {{0}}, {0}}};
    struct inputs *in = &value;
    check(rm_knots_braid_closure(&in->b3, &in->trefoil, NULL));
    check(rm_knots_braid_closure(&in->b2, &in->hopf, NULL));
    check(rm_knots_braid_closure(&in->b1, &in->kink, NULL));
```

### `component_count`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

- **Call:** `int32_t rm_knots_component_count(const rm_knots_pd *pd, size_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `size_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `size_t`. Unit: none (dimensionless). Meaning: A whole number: the count of loops. The empty diagram gives 1 (the unknot).
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
size_t out = 0;
check(rm_knots_component_count(&in->hopf, &out, NULL));
(void)printf("%zu\n", out);
```

<!-- output of capi/examples/functions.c -->
```text
2
```

- **Method:** It follows each loop from edge to edge and counts the loops.

### `writhe`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

- **Call:** `int32_t rm_knots_writhe(const rm_knots_pd *pd, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: A whole number (positive, zero or negative).
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_writhe(&in->trefoil, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
3
```

- **Method:** It adds the sign of each crossing.

### `linking_number`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

- **Call:** `int32_t rm_knots_linking_number(const rm_knots_pd *pd, size_t i, size_t j, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `i` | `size_t` | none | Component index, counted from 0. | Below the component count, and `i` differs from `j`. |
| `j` | `size_t` | none | Component index, counted from 0. | Below the component count, and `i` differs from `j`. |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: A whole number: half the sum of the signs of the crossings between the two loops.
- **Errors:**
  - `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_linking_number(&in->hopf, 0, 1, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
1
```

- **Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### `seifert_circle_count`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

- **Call:** `int32_t rm_knots_seifert_circle_count(const rm_knots_pd *pd, size_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `size_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `size_t`. Unit: none (dimensionless). Meaning: A whole number: the count of circles. The empty diagram gives 1.
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
size_t out = 0;
check(rm_knots_seifert_circle_count(&in->trefoil, &out, NULL));
(void)printf("%zu\n", out);
```

<!-- output of capi/examples/functions.c -->
```text
2
```

- **Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### `braid_closure`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

- **Call:** `int32_t rm_knots_braid_closure(const rm_knots_braid *b, rm_knots_pd *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `const rm_knots_braid *` | none | A braid. Read only. Not null. | 2 to 16 strands, 0 to 64 letters, each letter nonzero with absolute value below `strands`. |
| `out` | `rm_knots_pd *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `rm_knots_pd`: `count` crossings, each `[a, b, c, d]`, and `signs`. Unit: none (dimensionless). Meaning: A PD code of the closure.
- **Errors:**
  - A strand takes part in no letter, so the closure is not a valid diagram.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
rm_knots_pd out = {0};
check(rm_knots_braid_closure(&in->b3, &out, NULL));
show_pd(&out);
```

<!-- output of capi/examples/functions.c -->
```text
[4,2,5,1;1] [2,6,3,5;1] [6,4,1,3;1]
```

- **Method:** It joins the top of each strand to its bottom and numbers the edges.

### `exponent_sum`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

- **Call:** `int32_t rm_knots_exponent_sum(const rm_knots_braid *b, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `const rm_knots_braid *` | none | A braid. Read only. Not null. | 2 to 16 strands, 0 to 64 letters, each letter nonzero with absolute value below `strands`. |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: A whole number from -64 to 64.
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_exponent_sum(&in->b3, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
3
```

- **Method:** It counts the letters by sign.

### `handle_reduce`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

- **Call:** `int32_t rm_knots_handle_reduce(const rm_knots_braid *b, rm_knots_braid *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `const rm_knots_braid *` | none | A braid. Read only. Not null. | 2 to 16 strands, 0 to 64 letters, each letter nonzero with absolute value below `strands`. |
| `out` | `rm_knots_braid *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `rm_knots_braid`: `strands`, `len` and `letters`. Unit: none (dimensionless). Meaning: A new braid word with the same number of strands.
- **Errors:**
  - The work needs more than 4096 letters. The result has more than 64 letters.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
rm_knots_braid out = {0};
check(rm_knots_handle_reduce(&in->longword, &out, NULL));
show_braid(&out);
```

<!-- output of capi/examples/functions.c -->
```text
strands=3 letters=
```

- **Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### `is_trivial_braid`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

- **Call:** `int32_t rm_knots_is_trivial_braid(const rm_knots_braid *b, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `const rm_knots_braid *` | none | A braid. Read only. Not null. | 2 to 16 strands, 0 to 64 letters, each letter nonzero with absolute value below `strands`. |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: 1 when the braid is the identity, 0 when it is not.
- **Errors:**
  - The work needs more than 4096 letters.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_is_trivial_braid(&in->longword, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
1
```

- **Method:** It reduces the word by handle reduction and tests whether no letters stay.

### `braids_equal`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

- **Call:** `int32_t rm_knots_braids_equal(const rm_knots_braid *a, const rm_knots_braid *b, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const rm_knots_braid *` | none | A braid. Read only. Not null. | 2 to 16 strands, 0 to 64 letters, each letter nonzero with absolute value below `strands`. |
| `b` | `const rm_knots_braid *` | none | A braid. Read only. Not null. | 2 to 16 strands, 0 to 64 letters, each letter nonzero with absolute value below `strands`. |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: 1 when both words give the same braid.
- **Errors:**
  - The two words have different numbers of strands. The work needs more than 4096 letters.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_braids_equal(&in->longword, &in->empty3, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
1
```

- **Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### `sigma_compare`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

- **Call:** `int32_t rm_knots_sigma_compare(const rm_knots_braid *a, const rm_knots_braid *b, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `const rm_knots_braid *` | none | A braid. Read only. Not null. | 2 to 16 strands, 0 to 64 letters, each letter nonzero with absolute value below `strands`. |
| `b` | `const rm_knots_braid *` | none | A braid. Read only. Not null. | 2 to 16 strands, 0 to 64 letters, each letter nonzero with absolute value below `strands`. |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: `Less`, `Equal` or `Greater`.
- **Errors:**
  - The two words have different numbers of strands. The work needs more than 4096 letters.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_sigma_compare(&in->b3, &in->b1, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
1
```

- **Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### `burau_matrix`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

- **Call:** `int32_t rm_knots_burau_matrix(const rm_knots_braid *b, uint64_t *workspace, size_t capacity, rm_knots_laurent *out, size_t *written, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `b` | `const rm_knots_braid *` | none | A braid. Read only. Not null. | 2 to 16 strands, 0 to 64 letters, each letter nonzero with absolute value below `strands`. |
| `workspace` | `uint64_t *` | none | Work memory. Not null. | 33280 writable `uint64_t` words, distinct from the other arguments. |
| `capacity` | `size_t` | entries | Count of entries that `out` can hold. | At least `strands * strands`. |
| `out` | `rm_knots_laurent *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `written` | `size_t *` | entries | Output: count of entries written. Not null. | Writable `size_t`. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `rm_knots_laurent` array and `size_t`: `written` entries, row by row. Unit: none (dimensionless). Meaning: The count of entries written. The table goes in `out`, row by row.
- **Errors:**
  - `out` is too short. A coefficient or a polynomial is too large for its type.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
static uint64_t workspace[33280];
rm_knots_laurent entries[4];
size_t written = 0;
check(rm_knots_burau_matrix(&in->b3, workspace, 4, entries, &written, NULL));
for (size_t k = 0; k < written; ++k) { show_laurent(&entries[k]); }
```

<!-- output of capi/examples/functions.c -->
```text
low=0 coeffs=1,-1,1,-1
low=1 coeffs=1,-1,1
low=0 coeffs=1,-1,1
low=1 coeffs=1,-1
```

- **Method:** It multiplies one small matrix for each letter.

### `alexander_polynomial`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

- **Call:** `int32_t rm_knots_alexander_polynomial(const rm_knots_pd *pd, rm_knots_laurent *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | Knot (one component), 0 to 20 crossings. A valid PD code (see Number types). |
| `out` | `rm_knots_laurent *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `rm_knots_laurent`: `low` is the lowest exponent, `len` the count of coefficients, `coeffs[k]` the coefficient of the power `low + k`. Unit: none (dimensionless). Meaning: A Laurent polynomial in `t`. The unknot gives 1.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. A number is too large for its type.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
rm_knots_laurent out = {0};
check(rm_knots_alexander_polynomial(&in->trefoil, &out, NULL));
show_laurent(&out);
```

<!-- output of capi/examples/functions.c -->
```text
low=-1 coeffs=1,-1,1
```

- **Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### `conway_polynomial`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

- **Call:** `int32_t rm_knots_conway_polynomial(const rm_knots_pd *pd, rm_knots_laurent *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | Knot (one component), 0 to 20 crossings. A valid PD code (see Number types). |
| `out` | `rm_knots_laurent *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `rm_knots_laurent`: `low` is the lowest exponent, `len` the count of coefficients, `coeffs[k]` the coefficient of the power `low + k`. Unit: none (dimensionless). Meaning: A polynomial in `z`. The unknot gives 1.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
rm_knots_laurent out = {0};
check(rm_knots_conway_polynomial(&in->trefoil, &out, NULL));
show_laurent(&out);
```

<!-- output of capi/examples/functions.c -->
```text
low=0 coeffs=1,0,1
```

- **Method:** It computes the Alexander polynomial and writes it in `z`.

### `knot_determinant`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

- **Call:** `int32_t rm_knots_knot_determinant(const rm_knots_pd *pd, uint64_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | Knot (one component), 0 to 20 crossings. A valid PD code (see Number types). |
| `out` | `uint64_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `uint64_t`. Unit: none (dimensionless). Meaning: A whole number. The unknot gives 1.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. The number is too large for its type.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
uint64_t out = 0;
check(rm_knots_knot_determinant(&in->trefoil, &out, NULL));
(void)printf("%llu\n", (unsigned long long)out);
```

<!-- output of capi/examples/functions.c -->
```text
3
```

- **Method:** It takes the absolute value of the Alexander polynomial at -1.

### `arf_invariant`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

- **Call:** `int32_t rm_knots_arf_invariant(const rm_knots_pd *pd, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | Knot (one component), 0 to 20 crossings. A valid PD code (see Number types). |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: 0 or 1.
- **Errors:**
  - The diagram is a link. It has more than 20 crossings. A number is too large for its type.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_arf_invariant(&in->trefoil, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
1
```

- **Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### `kauffman_bracket`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

- **Call:** `int32_t rm_knots_kauffman_bracket(const rm_knots_pd *pd, rm_knots_laurent *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 24 crossings. A valid PD code (see Number types). |
| `out` | `rm_knots_laurent *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `rm_knots_laurent`: `low` is the lowest exponent, `len` the count of coefficients, `coeffs[k]` the coefficient of the power `low + k`. Unit: none (dimensionless). Meaning: A Laurent polynomial in `A`. The unknot gives 1.
- **Errors:**
  - The diagram has more than 24 crossings. A number is too large, or the result has too many terms.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
rm_knots_laurent out = {0};
check(rm_knots_kauffman_bracket(&in->trefoil, &out, NULL));
show_laurent(&out);
```

<!-- output of capi/examples/functions.c -->
```text
low=-7 coeffs=1,0,0,0,-1,0,0,0,0,0,0,0,-1
```

- **Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### `jones_polynomial`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

- **Call:** `int32_t rm_knots_jones_polynomial(const rm_knots_pd *pd, rm_knots_laurent *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 24 crossings. A valid PD code (see Number types). |
| `out` | `rm_knots_laurent *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `rm_knots_laurent`: `low` is the lowest exponent, `len` the count of coefficients, `coeffs[k]` the coefficient of the power `low + k`. Unit: none (dimensionless). Meaning: A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even.
- **Errors:**
  - The diagram has more than 24 crossings. A number is too large, or the result has too many terms.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
rm_knots_laurent out = {0};
check(rm_knots_jones_polynomial(&in->trefoil, &out, NULL));
show_laurent(&out);
```

<!-- output of capi/examples/functions.c -->
```text
low=2 coeffs=1,0,0,0,1,0,-1
```

- **Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### `homfly_polynomial`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

- **Call:** `int32_t rm_knots_homfly_polynomial(const rm_knots_pd *pd, rm_knots_poly2 *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 20 crossings. A valid PD code (see Number types). |
| `out` | `rm_knots_poly2 *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `rm_knots_poly2`: `coeffs[a+32][b+12]` is the coefficient of `v^a z^b`. Unit: none (dimensionless). Meaning: A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.
- **Errors:**
  - The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
static rm_knots_poly2 out;
check(rm_knots_homfly_polynomial(&in->trefoil, &out, NULL));
show_poly2(&out);
```

<!-- output of capi/examples/functions.c -->
```text
v^2 z^0: 2
v^2 z^2: 1
v^4 z^0: -1
```

- **Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### `braid_index_lower_bound`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

- **Call:** `int32_t rm_knots_braid_index_lower_bound(const rm_knots_pd *pd, size_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 20 crossings. A valid PD code (see Number types). |
| `out` | `size_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `size_t`. Unit: none (dimensionless). Meaning: A whole number, at least 1. The unknot gives 1.
- **Errors:**
  - The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
size_t out = 0;
check(rm_knots_braid_index_lower_bound(&in->trefoil, &out, NULL));
(void)printf("%zu\n", out);
```

<!-- output of capi/examples/functions.c -->
```text
2
```

- **Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### `is_alternating`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

- **Call:** `int32_t rm_knots_is_alternating(const rm_knots_pd *pd, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: 1 (true) or 0 (false). The empty diagram gives 1.
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_is_alternating(&in->trefoil, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
1
```

- **Method:** It follows each loop and checks that each crossing swaps over and under.

### `kink_count`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

- **Call:** `int32_t rm_knots_kink_count(const rm_knots_pd *pd, size_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `size_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `size_t`. Unit: none (dimensionless). Meaning: A whole number.
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
size_t out = 0;
check(rm_knots_kink_count(&in->kink, &out, NULL));
(void)printf("%zu\n", out);
```

<!-- output of capi/examples/functions.c -->
```text
1
```

- **Method:** It looks for a crossing whose two edges join each other.

### `remove_kinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

- **Call:** `int32_t rm_knots_remove_kinks(const rm_knots_pd *pd, rm_knots_pd *out, size_t *out_circles, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `rm_knots_pd *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `out_circles` | `size_t *` | none | Output: count of circles that the call dropped. Not null. | Writable `size_t`. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `rm_knots_pd` and `size_t`: the diagram without kinks and the count of dropped circles. Unit: none (dimensionless). Meaning: A pair: the new diagram and the count of kinks that it removed.
- **Errors:**
  - A smoothing in the work does not give a valid diagram.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
rm_knots_pd out = {0};
size_t dropped = 0;
check(rm_knots_remove_kinks(&in->kink, &out, &dropped, NULL));
show_pd(&out);
(void)printf("dropped=%zu\n", dropped);
```

<!-- output of capi/examples/functions.c -->
```text
(no crossings)
dropped=0
```

- **Method:** It smooths the crossing of each kink, one at a time, until none is left.

### `mirror`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

- **Call:** `int32_t rm_knots_mirror(const rm_knots_pd *pd, rm_knots_pd *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `rm_knots_pd *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `rm_knots_pd`: `count` crossings, each `[a, b, c, d]`, and `signs`. Unit: none (dimensionless). Meaning: A new PD code with each crossing changed from over to under. The labels stay.
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
rm_knots_pd out = {0};
check(rm_knots_mirror(&in->trefoil, &out, NULL));
show_pd(&out);
```

<!-- output of capi/examples/functions.c -->
```text
[1,4,2,5;-1] [5,2,6,3;-1] [3,6,4,1;-1]
```

- **Method:** It swaps the over and under strand at each crossing.

### `is_plus_adequate`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

- **Call:** `int32_t rm_knots_is_plus_adequate(const rm_knots_pd *pd, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: 1 (true) or 0 (false).
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_is_plus_adequate(&in->trefoil, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
1
```

- **Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### `is_minus_adequate`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

- **Call:** `int32_t rm_knots_is_minus_adequate(const rm_knots_pd *pd, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: 1 (true) or 0 (false).
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_is_minus_adequate(&in->trefoil, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
1
```

- **Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### `all_a_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

- **Call:** `int32_t rm_knots_all_a_state_circles(const rm_knots_pd *pd, size_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `size_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `size_t`. Unit: none (dimensionless). Meaning: A whole number. The empty diagram gives 1.
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
size_t out = 0;
check(rm_knots_all_a_state_circles(&in->trefoil, &out, NULL));
(void)printf("%zu\n", out);
```

<!-- output of capi/examples/functions.c -->
```text
2
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `all_b_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

- **Call:** `int32_t rm_knots_all_b_state_circles(const rm_knots_pd *pd, size_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `size_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `size_t`. Unit: none (dimensionless). Meaning: A whole number. The empty diagram gives 1.
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
size_t out = 0;
check(rm_knots_all_b_state_circles(&in->trefoil, &out, NULL));
(void)printf("%zu\n", out);
```

<!-- output of capi/examples/functions.c -->
```text
3
```

- **Method:** It joins the edges of each smoothing and counts the groups.

### `fox_coloring_count`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

- **Call:** `int32_t rm_knots_fox_coloring_count(const rm_knots_pd *pd, uint32_t p, uint64_t *out_lo, uint64_t *out_hi, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `p` | `uint32_t` | none | The prime modulus. | A prime below 65536. |
| `out_lo` | `uint64_t *` | none | Output: the low or high 64 bits of the count. Not null. | Writable `uint64_t`. |
| `out_hi` | `uint64_t *` | none | Output: the low or high 64 bits of the count. Not null. | Writable `uint64_t`. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `uint64_t` pair: the count is `out_lo + 2^64 * out_hi`. Unit: none (dimensionless). Meaning: A whole number. It includes the colourings that use one colour only. The unknot gives `p`.
- **Errors:**
  - `p` is not a prime below 65536. The count does not fit its type.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
uint64_t lo = 0;
uint64_t hi = 0;
check(rm_knots_fox_coloring_count(&in->trefoil, 3, &lo, &hi, NULL));
(void)printf("lo=%llu hi=%llu\n", (unsigned long long)lo, (unsigned long long)hi);
```

<!-- output of capi/examples/functions.c -->
```text
lo=9 hi=0
```

- **Method:** It solves the colour rule as a set of linear equations modulo `p`.

### `fox_coloring_count_mod`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

- **Call:** `int32_t rm_knots_fox_coloring_count_mod(const rm_knots_pd *pd, uint32_t n, uint64_t *out_lo, uint64_t *out_hi, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `n` | `uint32_t` | none | The modulus. | At least 2. |
| `out_lo` | `uint64_t *` | none | Output: the low or high 64 bits of the count. Not null. | Writable `uint64_t`. |
| `out_hi` | `uint64_t *` | none | Output: the low or high 64 bits of the count. Not null. | Writable `uint64_t`. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `uint64_t` pair: the count is `out_lo + 2^64 * out_hi`. Unit: none (dimensionless). Meaning: A whole number. It includes the colourings that use one colour only. The unknot gives `n`.
- **Errors:**
  - `n` is outside the range 2 to 65535. The count does not fit its type.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
uint64_t lo = 0;
uint64_t hi = 0;
check(rm_knots_fox_coloring_count_mod(&in->trefoil, 4, &lo, &hi, NULL));
(void)printf("lo=%llu hi=%llu\n", (unsigned long long)lo, (unsigned long long)hi);
```

<!-- output of capi/examples/functions.c -->
```text
lo=4 hi=0
```

- **Method:** It reduces the equations for each prime power of `n` and combines the results.

### `is_fox_colorable`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

- **Call:** `int32_t rm_knots_is_fox_colorable(const rm_knots_pd *pd, uint32_t n, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `n` | `uint32_t` | none | The modulus. | At least 2. |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: 1 (true) or 0 (false).
- **Errors:**
  - `n` is outside the range 2 to 65535.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_is_fox_colorable(&in->trefoil, 5, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
0
```

- **Method:** It compares the number of colourings with the number of one-colour ones.

### `is_tricolorable`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

- **Call:** `int32_t rm_knots_is_tricolorable(const rm_knots_pd *pd, int32_t *out, rm_knots_error_detail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pd` | `const rm_knots_pd *` | none | The diagram. Read only. Not null. | 0 to 64 crossings. A valid PD code (see Number types). |
| `out` | `int32_t *` | none | Output. Not null. Unchanged when the call fails. | Writable, aligned, distinct from all inputs. |
| `detail` | `rm_knots_error_detail *` | none | Optional error detail. May be `NULL`. Written once. | Aligned, writable, distinct from all other arguments. |

- **Result:** The function returns an `int32_t` status. On status 0 it writes the result to the output. Type: `int32_t`. Unit: none (dimensionless). Meaning: 1 (true) or 0 (false).
- **Errors:**
  - This function has no error of its own, apart from the status codes below.
  - Status `RM_KNOTS_INVALID_INPUT` (1): an input is wrong. Read the argument position in the status and `detail.field`. Correct that argument.
  - Status `RM_KNOTS_NO_VALUE` (2): the library has no representable result, for example the number is too large. Use a smaller input.
  - Status `RM_KNOTS_NULL_POINTER` (3): an input or output pointer is `NULL`. Pass a valid pointer.
  - Status `RM_KNOTS_PANIC` (4): a core call panicked. Report it on the issues page.
- **Example:** the program `capi/examples/functions.c` has one function for each library function. The example is the body of that function. `in` holds the diagrams `trefoil`, `hopf` and `kink` (closures of braids) and the braids `b3`, `b1`, `b2`, `empty3` and `longword`. It prints:

```c
int32_t out = 0;
check(rm_knots_is_tricolorable(&in->trefoil, &out, NULL));
(void)printf("%d\n", (int)out);
```

<!-- output of capi/examples/functions.c -->
```text
1
```

- **Method:** It checks for a colouring modulo 3 that is not constant.

## Prebuilt archives

Prebuilt C archives are on the releases page: https://github.com/ricemath/ricemath-knots/releases

Each archive has this name: `ricemath-knots-capi-<version>-<target>.tar.gz`. On Windows the name ends in `.zip`. An archive for a fixed processor level has the level at the end of the name: `ricemath-knots-capi-<version>-<target>-<level>.tar.gz`.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| `ricemath-knots-capi-<version>-<target>` (normal, recommended) | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` | baseline | Runs on every processor of its target. Use this one unless you know your processor. |
| `ricemath-knots-capi-<version>-<target>-x86-64-v3` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | `x86-64-v3` | Needs avx, avx2, bmi1, bmi2, f16c, fma, lzcnt and movbe. |
| `ricemath-knots-capi-<version>-<target>-x86-64-v4` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | `x86-64-v4` | Needs the v3 features and avx512f, avx512bw, avx512cd, avx512dq and avx512vl. |

The level builds do not use fused multiply-add, so every result has the same bits as the normal archive.

A program stops on a processor below the level of its archive. To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows the levels that the processor supports, for example `x86-64-v3 (supported, searched)`.

A release text can say `<target> <level>: built and not run`. The build machine had no processor of that level, so the archive was built and not tested.

Each archive has the header `include/ricemath_knots.h`, a shared library and a static library in `lib/`, and the licence files.

Each release has a file `SHA256SUMS.txt`. Download it with the archives. Then run this command in the same folder:

```sh
sha256sum -c SHA256SUMS.txt
```

## Errors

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

### The error detail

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

## Number types

All 31 functions in the [number-form index](number-forms.tsv) have the reason
`no real number`: their inputs and results are exact integers, diagrams, braids,
or polynomials with integer coefficients. Their `f32`, `ratio`, and `integer`
columns are all `-`. None has an `_f32`, `_ratio`, or `_i64` form; a `-` means
that form does not exist. The three version and error helpers have no real
parameters either. The C generator checks the index against the declarations.

For example, `rm_knots_writhe` on an empty diagram writes the integer `0` and
returns status `0`. A polynomial coefficient stored as `int64_t` can hold
`9007199254740993` (2^53 + 1) exactly. Keep it as an integer: C silently converts
an `int64_t` to `double` in a floating-point expression, which can lose precision
above 2^53. An `int32_t` converts to `int64_t` without loss.

There is no real parameter here to receive a `float`, an integer-to-ratio
argument, a zero denominator, or a value above the range of `float`. Examples
of those forms would call functions that do not exist. The `double` members of
`rm_knots_error_detail` are reserved diagnostic fields, not numeric inputs or
invariant results.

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

The five Dehornoy functions have a work capacity of 4096 letters. Polynomial windows, integer overflow and work capacity can prevent a representable result. Crossing limits bound inputs, not run time: bracket and HOMFLY-PT take exponential time.

## Accuracy

Every result is an exact integer, so there is no rounding and no tolerance. The tests compare each result of the C library with the result of the Rust crate and with exact values that separate code computed from the same input. The values are equal in every case. The largest error is 0.

## Release notes

- **Next release:** the C library `capi/` has a static library, a shared library, a no_std static library and the header `capi/include/ricemath_knots.h`. It has all 31 functions. It is not in a package registry.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

## Technical notes

With the microcontroller target installed, build a no_std static library:

```sh
cargo rustc --release -p ricemath-knots-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The firmware links one Rust static library. Its panic handler loops forever. The default host build catches unwinding panics and returns kind `panic`. An aborting panic cannot be caught. The core functions report errors rather than panic.

The header is generated from `capi/src/lib.rs` by `python3 -I tools/gen_capi.py`. The gate checks it with `--check`. Do not edit the generated header. The gate compiles each example against the static and the shared library and compares the output with this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
