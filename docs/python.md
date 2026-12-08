# Python bindings

## Install

Install the package from PyPI:

```sh
pip install pyrmathknots
```

Then import it:

```python
import pyrmathknots
```

The package needs Python 3.11 or newer.
The workflow `.github/workflows/wheels.yml` builds wheels with maturin-action for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows AMD64

### Build from source

You need a copy of the repository, a Rust toolchain and maturin.
Run this command from the repository root:

```sh
cd python && maturin build --release --locked --out ../target/wheels
```

To build for a different target, add `--target <triple>`.
The command writes the wheel to `target/wheels`.

The gate builds the wheel and installs it in a new virtual environment.
It checks that `import pyrmathknots` uses `pyrmathknots._native_pyo3`.
It also replays the fixture results through the wheel with equal bits.

The wheel also holds the ctypes layer. This layer is the fallback when the compiled module does not import.
The wheel holds no C library.
Thus the fallback needs `RICEMATH_KNOTS_LIB` or a repository build of the C library (see Setup).

## Status

The repository package `python/pyrmathknots` is built with maturin into platform
wheels named `pyrmathknots` (tag `cp311-abi3-<platform>`). The wheel uses the compiled module `pyrmathknots._native_pyo3`
(the abi3 pyo3 module of `python/pyo3/`), and it also holds the ctypes layer
(`_native.py`, `_functions.py`, `_errors.py`). Python 3.11 or newer is required. The
package uses only the Python standard library at runtime; maturin, pytest and ruff
are development tools used by the gate.

## Why ctypes

`ctypes` calls the existing C interface without a Python extension build or an
additional runtime dependency. The Rust core computes every invariant; Python
converts inputs, copies results into Python values and raises exceptions from
caller-owned C error details. See [c-api.md](c-api.md) for the C contracts.

## Setup

From the repository root, build the shared library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-knots-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the package importable from the checkout. By default,
it loads `_lib/` next to `_native.py` when an installed wheel holds it, else
the release library under this checkout: `target/release/` followed
by `libricemath_knots_capi.so` on Linux, `libricemath_knots_capi.dylib` on macOS,
or `ricemath_knots_capi.dll` on Windows. To use another built library, set
`RICEMATH_KNOTS_LIB` to its full path as well as setting `PYTHONPATH`:

```sh
PYTHONPATH=python RICEMATH_KNOTS_LIB="$PWD/target/release/libricemath_knots_capi.so" python3 python/examples/example.py
```

An explicit override is authoritative; a load failure raises
`LibraryNotFoundError` with the attempted paths. The package version
`pyrmathknots.__version__` comes from `rm_knots_version()`.

## API

All quantities are dimensionless and exact. Functions accept positional or
keyword arguments. `pd` accepts a `PdCode` or a sequence of four-label crossing
sequences. The C library reconstructs orientation from labels; input `signs`
are not used. An empty crossing sequence represents one unknot. A PD code has
at most 64 crossings. Labels must meet the C planarity and orientation rules.
`b` and `a` are `BraidWord` values with 2 through 16 strands, at most 64 letters,
and generators `+i` or `-i` with `1 <= i < strands`. Values are checked when a
function is called, rather than when the Python data object is constructed.

The C column names the underlying function; Python manages output pointers,
workspaces and error detail. Polynomial coefficients have checked `i64`
arithmetic in the core. Overflow and capacity limits raise `NoValueError`.
Crossing limits bound inputs, not execution time: bracket and HOMFLY-PT costs
can grow exponentially.

| Python function | C function | Python result and limits |
|---|---|---|
| `alexander_polynomial(pd)` | `rm_knots_alexander_polynomial` | `LaurentPoly` in t; knot, at most 20 crossings |
| `conway_polynomial(pd)` | `rm_knots_conway_polynomial` | `LaurentPoly` in z; knot, at most 20 crossings |
| `knot_determinant(pd)` | `rm_knots_knot_determinant` | `int` (u64); knot, at most 20 crossings |
| `arf_invariant(pd)` | `rm_knots_arf_invariant` | `int`, 0 or 1; knot |
| `braid_closure(b)` | `rm_knots_braid_closure` | `PdCode`; every strand position must occur in a letter |
| `exponent_sum(b)` | `rm_knots_exponent_sum` | `int`, sum of generator signs |
| `fox_coloring_count(pd, p)` | `rm_knots_fox_coloring_count` | `int` (u128), including monochromatic colourings; prime p below 65536 |
| `is_tricolorable(pd)` | `rm_knots_is_tricolorable` | `bool`, nonconstant 3-colouring exists |
| `fox_coloring_count_mod(pd, n)` | `rm_knots_fox_coloring_count_mod` | `int` (u128); composite moduli allowed |
| `is_fox_colorable(pd, n)` | `rm_knots_is_fox_colorable` | `bool`, nonconstant n-colouring exists |
| `handle_reduce(b)` | `rm_knots_handle_reduce` | `BraidWord`, at most 64 output letters; 4096-letter work capacity |
| `is_trivial_braid(b)` | `rm_knots_is_trivial_braid` | `bool`, braid is the identity |
| `braids_equal(a, b)` | `rm_knots_braids_equal` | `bool`; equal strand counts required |
| `sigma_compare(a, b)` | `rm_knots_sigma_compare` | `Ordering`; equal strand counts required |
| `burau_matrix(b, out)` | `rm_knots_burau_matrix` | `int`, entries written into caller list `out`, row-major; capacity at least strands squared |
| `component_count(pd)` | `rm_knots_component_count` | `int`, number of components |
| `writhe(pd)` | `rm_knots_writhe` | `int`, signed crossing sum |
| `linking_number(pd, i, j)` | `rm_knots_linking_number` | `int`; distinct zero-based component indices |
| `kauffman_bracket(pd)` | `rm_knots_kauffman_bracket` | `LaurentPoly` in A; at most 24 crossings |
| `jones_polynomial(pd)` | `rm_knots_jones_polynomial` | `LaurentPoly` in s = t^(1/2); at most 24 crossings |
| `all_a_state_circles(pd)` | `rm_knots_all_a_state_circles` | `int`, all-A state circle count |
| `all_b_state_circles(pd)` | `rm_knots_all_b_state_circles` | `int`, all-B state circle count |
| `is_plus_adequate(pd)` | `rm_knots_is_plus_adequate` | `bool`, plus adequacy |
| `is_minus_adequate(pd)` | `rm_knots_is_minus_adequate` | `bool`, minus adequacy |
| `homfly_polynomial(pd)` | `rm_knots_homfly_polynomial` | `Poly2` in v,z; at most 20 crossings |
| `braid_index_lower_bound(pd)` | `rm_knots_braid_index_lower_bound` | `int`, HOMFLY-PT lower bound |
| `mirror(pd)` | `rm_knots_mirror` | `PdCode`, mirror diagram |
| `seifert_circle_count(pd)` | `rm_knots_seifert_circle_count` | `int`, oriented smoothing circle count |
| `is_alternating(pd)` | `rm_knots_is_alternating` | `bool`, diagram alternates |
| `kink_count(pd)` | `rm_knots_kink_count` | `int`, Reidemeister I kink count |
| `remove_kinks(pd)` | `rm_knots_remove_kinks` | `(PdCode, int)`, remaining diagram and dropped circle count |

The following result and input types are immutable data objects. Use tuples
for their sequence fields. `burau_matrix` is the one function that writes a
caller-owned list: initialize it with `strands * strands` entries such as
`LaurentPoly(0, ())`; the function replaces the written entries on success.

| Python type | C representation | Fields or values |
|---|---|---|
| `PdCode` | `rm_knots_pd` | `crossings`: tuple of four-label tuples; `signs`: tuple of signs (default empty) |
| `BraidWord` | `rm_knots_braid` | `strands`: int; `letters`: tuple of signed generators |
| `LaurentPoly` | `rm_knots_laurent` | `low`: lowest exponent; `coeffs`: tuple of coefficients, at most 128; coefficient i multiplies x^(low+i) |
| `Poly2` | `rm_knots_poly2` | `coeffs`: 64 tuples of 32 coefficients; entry `[v+32][z+12]`, v in -32..31 and z in -12..19 |
| `Ordering` | `int32_t` | `LESS = -1`, `EQUAL = 0`, `GREATER = 1` |

C failures raise the following classes. Conversion failures before the C call
can also raise ordinary `ValueError`, `TypeError` or `OverflowError`.

| Python error | C kind | Meaning |
|---|---|---|
| `KnotsError` | Any nonzero status | Base class for C failures |
| `InvalidInputError` | 1, invalid_input | Also a `ValueError`; input violates the core contract |
| `NoValueError` | 2, no_value | Also an `ArithmeticError`; result or work exceeds capacity |
| `NullPointerError` | 3, null_pointer | Required C pointer is null |
| `PanicError` | 4, panic | Rust panic caught at the C boundary |
| `UnknownError` | Other nonzero kind | Unknown or future error |
| `LibraryNotFoundError` | No C status | `OSError` subclass raised while loading the shared library |

`KnotsError` exposes `status` (full C code), `kind` (low byte), `kind_name`
(from `rm_knots_error_kind_name`), `name` (the core detail field, such as
`crossings` or `letters`), `reason` and `position`. Position is the zero-based
C argument index when the status encodes one, otherwise `None`. The C argument
may contain the named core field. Optional numeric attributes `expected`,
`found`, `index`, `expected_value` and `found_value` exist only when the C detail
presence bits are set. Current errors leave those bits clear. All information
is copied into the exception before the call buffer expires.

## Threads

The C library has no mutable call state and stores no last error. Each Python
call creates its own detail struct, converted inputs and result buffers.
`ctypes` releases the Python interpreter lock while executing C. Calls can
therefore run concurrently with shared immutable inputs. Use separate `out`
lists for concurrent `burau_matrix` calls; do not mutate inputs during a call.

`python/tests/test_threads.py::test_threads_equal_serial` uses
`ThreadPoolExecutor(max_workers=8)` to replay every native result row four
times. It compares each result bit for bit with a serial run, or compares the
exception class, `status` and `name`, with a 20-second total test limit.
This checks consistency, not a speedup guarantee.

## Equal bits

The core returns exact integers and integer polynomials; no tolerance applies.
Python combines the two C u64 Fox count words into one exact integer. Native
fixture transport uses hex words: integer arguments and small scalar results
use their f64 encodings; coefficients and determinant use raw 64-bit words,
and u128 counts use low and high words. These encodings are test transport,
not floating-point invariant calculations.

`python/tests/test_replay.py` reuses the native `fixture_results` output to
compare values, status and detail names. `RICEMATH_KNOTS_RESULTS` names that
generated result file. The gate builds it offline and runs the Python tests:

```sh
mkdir -p target/python
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-knots-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python RICEMATH_KNOTS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
```

## Example

[python/examples/example.py](../python/examples/example.py) closes the same
braid as [the C example](../capi/examples/example.c), prints its exact invariants,
checks a braid relation and reports an invalid component index. Run it with
the Setup command above. `python/tests/test_example.py::test_example_output`
runs it in a subprocess and checks this nonempty block against both its output
and the C example block in [c-api.md](c-api.md).
`test_document_api` also checks the sections and every public `__all__` name.

<!-- expected output of python/examples/example.py -->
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

## pyo3 module and the import switch

`import pyrmathknots` uses `pyrmathknots._native_pyo3` (the pyo3 module of `python/pyo3/`) when it can be
imported, else the ctypes layer over the C library. Both give the same public names, parameter names,
results, error classes, fields and messages; `python/tests/test_bdd_pyo3_api_parity.py` checks this.
The pyo3 functions release the GIL around the core call. A PD code may also be given as a flat,
one-dimensional, C-contiguous buffer of format `B` (bytes, bytearray, `array.array("B")`, memoryview),
four labels per crossing; another buffer raises `ValueError` in both layers. The knots crate has exact
integer results only, so no function has f64 or f32 forms. The result types live in
`pyrmathknots._types`, which does not load the C library.

## Call overhead: ctypes and pyo3

A ctypes call converts each argument into a C struct, calls through libffi and copies
the C result struct back into Python objects. A pyo3 call converts the arguments
straight into the Rust types and calls the core without a C struct or a libffi step.
This makes the fixed cost of each call smaller with pyo3. For large diagrams the core
computation takes most of the time in both layers.

`python/examples/call_overhead.py` times one call through `pyrmathknots._functions` (the
ctypes layer, with `RICEMATH_KNOTS_LIB` set) and through `pyrmathknots._native_pyo3`. The
gate runs it and writes its output to `target/python/call_overhead.txt`. One run on a
Linux x86_64 worker (Python 3.14, release build, best of 3 x 300 calls) gave:

| function           | diagram     | ctypes (us) | pyo3 (us) | ctypes / pyo3 |
|--------------------|-------------|------------:|----------:|--------------:|
| `writhe`           | 3 crossings |       40.72 |      5.22 |          7.80 |
| `jones_polynomial` | 3 crossings |       55.58 |     13.73 |          4.05 |
| `writhe`           | 12 crossings|       86.36 |      9.40 |          9.18 |
| `jones_polynomial` | 12 crossings|     1060.77 |    910.11 |          1.17 |

The numbers change from machine to machine; the trend is what counts: a cheap call is
4 to 9 times faster through pyo3, and an expensive call is about the same.
