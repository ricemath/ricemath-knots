"""Replay every fixture row through the Python package and compare with the Rust core bits.

The line format is the one of the native example `fixture_results`: `R`, file, function
number, case, arguments, results, status, detail field (tab between the fields; lists are
f64 values as 16 hex digits, `-` for none), and last `END <count>`. The helpers
`read_results`, `decode_args` and `compare_line` are imported by the thread test of the
next part.
"""

import os
import struct
from pathlib import Path

import pytest
import ricemath_knots as k
from ricemath_knots._errors import KnotsError
from ricemath_knots._functions import FUNCTIONS

VARIABLE = "RICEMATH_KNOTS_RESULTS"
MASK = (1 << 64) - 1
MAX_REPORTED = 10
# Function name -> (kind of argument layout, number of leading integer arguments).
# Kinds: "pd" (leading integers, then crossings), "braid" (strands, letters), "pair" (two braids).
LAYOUT = {
    "alexander_polynomial": ("pd", 0),
    "conway_polynomial": ("pd", 0),
    "knot_determinant": ("pd", 0),
    "arf_invariant": ("pd", 0),
    "braid_closure": ("braid", 0),
    "exponent_sum": ("braid", 0),
    "fox_coloring_count": ("pd", 1),
    "is_tricolorable": ("pd", 0),
    "fox_coloring_count_mod": ("pd", 1),
    "is_fox_colorable": ("pd", 1),
    "handle_reduce": ("braid", 0),
    "is_trivial_braid": ("braid", 0),
    "braids_equal": ("pair", 0),
    "sigma_compare": ("pair", 0),
    "burau_matrix": ("braid", 0),
    "component_count": ("pd", 0),
    "writhe": ("pd", 0),
    "linking_number": ("pd", 2),
    "kauffman_bracket": ("pd", 0),
    "jones_polynomial": ("pd", 0),
    "all_a_state_circles": ("pd", 0),
    "all_b_state_circles": ("pd", 0),
    "is_plus_adequate": ("pd", 0),
    "is_minus_adequate": ("pd", 0),
    "homfly_polynomial": ("pd", 0),
    "braid_index_lower_bound": ("pd", 0),
    "mirror": ("pd", 0),
    "seifert_circle_count": ("pd", 0),
    "is_alternating": ("pd", 0),
    "kink_count": ("pd", 0),
    "remove_kinks": ("pd", 0),
}
RAW_RESULT = {"knot_determinant"}
WIDE_RESULT = {"fox_coloring_count", "fox_coloring_count_mod"}


def number(value: int) -> str:
    """Return the f64 bits of an integer as 16 hex digits."""
    return struct.pack(">d", value).hex()


def raw(value: int) -> str:
    """Return a 64-bit two's complement word as 16 hex digits."""
    return f"{value & MASK:016x}"


def read_results() -> tuple[list[list[str]], int]:
    """Read the `R` lines and the `END` count; fail, naming the variable, when it is unset."""
    path = os.environ.get(VARIABLE)
    if not path:
        pytest.fail(f"{VARIABLE} is not set: it names the file that fixture_results writes")
    rows, end = [], -1
    for line in Path(path).read_text().splitlines():
        if line.startswith("END "):
            end = int(line[4:])
        elif line:
            rows.append(line.split("\t"))
    return rows, end


def words(field: str) -> list[str]:
    """Split a list field into its hex words."""
    return [] if field == "-" else field.split(",")


def decode_args(field: str) -> list[int]:
    """Decode the f64 argument words of a line into integers."""
    return [int(struct.unpack(">d", bytes.fromhex(h))[0]) for h in words(field)]


def build_call(name: str, args: list[int]) -> list[object]:
    """Turn the flat argument list of a line into the arguments of the package function."""
    kind, lead = LAYOUT[name]
    if kind == "braid":
        braid = k.BraidWord(args[0], tuple(args[1:]))
        if name == "burau_matrix":
            return [braid, [k.LaurentPoly(0, ())] * min(args[0], 64) ** 2]
        return [braid]
    if kind == "pair":
        length = args[0]
        first = k.BraidWord(args[1], tuple(args[2 : 2 + length]))
        return [first, k.BraidWord(args[2 + length], tuple(args[3 + length :]))]
    rest = args[lead:]
    return [[rest[i : i + 4] for i in range(0, len(rest), 4)], *args[:lead]]


def laurent_bits(value: k.LaurentPoly) -> list[str]:
    """Bits of a Laurent polynomial: low exponent, length, coefficients."""
    return [number(value.low), number(len(value.coeffs)), *map(raw, value.coeffs)]


def image_bits(value: k.PdCode) -> list[str]:
    """Bits of a diagram: count, labels, signs."""
    return [
        number(len(value.crossings)),
        *[number(x) for row in value.crossings for x in row],
        *[number(x) for x in value.signs],
    ]


def poly2_bits(value: k.Poly2) -> list[str]:
    """Bits of a two-variable polynomial: term count, then (v, z, coefficient) terms."""
    terms = [
        (v, z, value.coeffs[v + 32][z + 12])
        for v in range(-32, 32)
        for z in range(-12, 20)
        if value.coeffs[v + 32][z + 12]
    ]
    return [number(len(terms)), *[w for v, z, c in terms for w in (number(v), number(z), raw(c))]]


def result_bits(name: str, args: list[object], result: object) -> list[str]:
    """Bits of the result of one call, in the layout of the native example."""
    out = [number(int(result)) if isinstance(result, int) else ""]
    if name == "burau_matrix":
        out = [w for poly in args[1][:result] for w in laurent_bits(poly)]
    elif name == "handle_reduce":
        out = [number(result.strands), number(len(result.letters)), *map(number, result.letters)]
    elif name == "remove_kinks":
        out = [*image_bits(result[0]), number(result[1])]
    elif isinstance(result, k.LaurentPoly):
        out = laurent_bits(result)
    elif isinstance(result, k.Poly2):
        out = poly2_bits(result)
    elif isinstance(result, k.PdCode):
        out = image_bits(result)
    elif name in RAW_RESULT:
        out = [raw(result)]
    elif name in WIDE_RESULT:
        out = [raw(result), raw(result >> 64)]
    return out


def compare_line(fields: list[str]) -> str | None:
    """Replay one `R` line through the package; return the difference or None."""
    _, file, index, case, args, results, status, detail = fields
    name = FUNCTIONS[int(index)][0]
    at = f"{file} {name} {case}"
    try:
        call = build_call(name, decode_args(args))
        outcome = getattr(k, name)(*call)
    except KnotsError as error:
        got = (error.status, error.name or "-")
        return None if got == (int(status), detail) else f"{at}: want {(status, detail)}, got {got}"
    except (ValueError, TypeError, OverflowError) as error:
        return f"{at}: the package raised {type(error).__name__}: {error}"
    if int(status) != 0:
        return f"{at}: want status {status} ({detail}), got a result"
    got = result_bits(name, call, outcome)
    return None if got == words(results) else f"{at}: want {words(results)}, got {got}"


def test_fixture_rows_replay() -> None:
    """Given the native results, every `R` line has the same bits, status and detail field."""
    rows, _ = read_results()
    differences = [d for r in rows if (d := compare_line(r)) is not None]
    assert not differences, f"{len(differences)} differences; first: " + "; ".join(
        differences[:MAX_REPORTED]
    )


def test_every_function_covered() -> None:
    """Given the file, every function has a table entry and the `R` count equals `END`."""
    rows, end = read_results()
    assert {name for name, _ in FUNCTIONS} == set(LAYOUT)
    assert all(r[0] == "R" and len(r) == 8 for r in rows)
    assert len(rows) == end
    assert {int(r[2]) for r in rows} == set(range(len(FUNCTIONS)))
