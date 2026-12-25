# pyrmathknots: notes for Python users

## Number types

Every result is an exact integer.
The package has no floating-point function and no `f32` form.
Give integers as Python `int` values.
A `float` argument raises an error.

```python
import pyrmathknots as k

knot = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.fox_coloring_count(knot, 3))
try:
    k.is_fox_colorable(knot, 3.0)
except ValueError as error:
    print(error)
```

The first line prints `9`.
The second line prints `modulus requires a uint32 integer`.
A Fox colouring count is an exact Python `int` of at most 128 bits.
A polynomial coefficient is a signed 64-bit integer.

## Sequences and buffers

You can give a PD code as a `PdCode`, as a sequence of four-label sequences, or as a flat buffer.
The buffer must be one-dimensional and C-contiguous, with format `B`.
`bytes`, `bytearray`, `array.array("B")` and `memoryview` work.
Any other buffer raises `ValueError`.
Result polynomials and diagrams are tuples.

```python
import pyrmathknots as k

knot = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
flat = bytes(label for row in knot.crossings for label in row)
print(k.writhe(flat))
print(k.writhe([[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]))
```

Both lines print `3`.
A label must be an integer from 0 to 255.
A row with another size, or a label that is out of range, raises `ValueError`.

## NaN and infinity

The package has no floating-point input.
A `float` label, such as `nan` or `inf`, raises an error.
No function returns a `float`.

## Exceptions

A failed calculation raises a subclass of `KnotsError`.
Each class matches a status kind of the C library and an error of the Rust crate.

| Class | C kind and status | Also a | Rust error |
| --- | --- | --- | --- |
| `InvalidInputError` | `invalid_input` (1) | `ValueError` | `InvalidInput` |
| `NoValueError` | `no_value` (2) | `ArithmeticError` | `NoValue` |
| `NullPointerError` | `null_pointer` (3) | none | none |
| `PanicError` | `panic` (4) | none | none |
| `UnknownError` | any other status | none | none |

`LibraryNotFoundError` is a subclass of `OSError`.
The package raises it when the C library does not load.
A `KnotsError` has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`name` is the name of the input that is not valid.
`position` is the zero-based index of the argument, or `None`.

```python
import pyrmathknots as k

knot = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
try:
    k.linking_number(knot, 0, 1)
except k.InvalidInputError as error:
    print(error.kind_name, error.name, error.position)
```

The code prints `invalid_input j 2`.

## Keyword arguments

Each function accepts positional or keyword arguments.
The parameter names are `pd` for a PD code and `b`, `a` for braid words.
Other names are `p`, `n`, `i`, `j` and `out`.

```python
import pyrmathknots as k

knot = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.fox_coloring_count(pd=knot, p=3))
```

The functions have no default parameter values.
Every parameter is required.

## Threads and the GIL

The compiled module releases the GIL during the core calculation.
The ctypes layer also releases the GIL while the C code runs.
Calls from different threads can run at the same time.
Use a separate `out` list for each `burau_matrix` call.

## The compiled module and the ctypes layer

The package uses the compiled pyo3 module `pyrmathknots._native_pyo3` when it imports.
Otherwise it uses the ctypes layer over the C library.
Both layers give the same names, results and error classes.
The name of the module in use is `pyrmathknots._impl.__name__`.
The value is `None` when the package uses the ctypes layer.

```python
import pyrmathknots as k

print(k._impl is None or k._impl.__name__ == "pyrmathknots._native_pyo3")
```

The code prints `True`.

## Differences from the Rust API

The Rust crate `ricemath-knots` returns `Result` values.
The Python functions raise exceptions instead.
A Rust `u128` Fox count is a Python `int`.
A `LaurentPoly` has the fields `low` and `coeffs`.
The Rust type has the methods `low_exponent()` and `coefficients()`.
`low` is `0` for the zero polynomial.
`remove_kinks` returns a tuple of a `PdCode` and an `int`.
`burau_matrix` writes its result into the list `out` and returns the number of entries.
A function that answers yes or no returns a Python `bool`.
`sigma_compare` returns an `Ordering` value: `LESS`, `EQUAL` or `GREATER`.

## Source package and free-threaded Python

The source package holds the Rust sources and no built C library.
The pyo3 module file carries the C functions, and the ctypes layer loads them from that file.
The free-threaded build uses the feature `free-threaded` and not the feature `abi3`.
The workflow `wheels.yml` builds both, with artifact names that start with `extra-`.
