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
from typing import Any, cast

import pyrmknots as k
import pytest
from pyrmknots._types import FUNCTIONS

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


def decode_args(field: str) -> list[int]:
    """Decode the f64 argument words of a line into integers."""
    hexes = [] if field == "-" else field.split(",")
    return [int(struct.unpack(">d", bytes.fromhex(h))[0]) for h in hexes]


def build_call(name: str, args: list[int]) -> list[Any]:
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


def result_bits(name: str, args: list[Any], value: object) -> list[str]:
    """Bits of the result of one call, in the layout of the native example."""
    result = cast("Any", value)
    out = [number(int(result)) if isinstance(value, int) else ""]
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
    except k.KnotsError as error:
        got = (error.status, error.name or "-")
        return None if got == (int(status), detail) else f"{at}: want {(status, detail)}, got {got}"
    except (ValueError, TypeError, OverflowError) as error:
        return f"{at}: the package raised {type(error).__name__}: {error}"
    if int(status) != 0:
        return f"{at}: want status {status} ({detail}), got a result"
    got = result_bits(name, call, outcome)
    want = [] if results == "-" else results.split(",")
    return None if got == want else f"{at}: want {want}, got {got}"


def test_fixture_rows_replay() -> None:
    """Given the native results, every `R` line has the same bits, status and detail field."""
    rows, _ = read_results()
    differences = [d for r in rows if (d := compare_line(r)) is not None]
    assert not differences, f"{len(differences)} differences; first: " + "; ".join(
        differences[:MAX_REPORTED]
    )


def test_replay_layer() -> None:
    """Given RICEMATH_KNOTS_REPLAY_LAYER (set by the gate wheel step), the replay uses that layer."""
    want = os.environ.get("RICEMATH_KNOTS_REPLAY_LAYER")
    impl = cast("Any", k)._impl
    got = "pyrmknots._functions" if impl is None else impl.__name__
    assert want in (None, got), f"the replay runs through {got}, not {want}"


def test_every_function_covered() -> None:
    """Given the file, every function has a table entry and the `R` count equals `END`."""
    rows, end = read_results()
    assert {name for name, _ in FUNCTIONS} == set(LAYOUT)
    assert all(r[0] == "R" and len(r) == 8 for r in rows)
    assert len(rows) == end
    assert {int(r[2]) for r in rows} == set(range(len(FUNCTIONS)))


FRESH = Path(__file__).resolve().parents[2] / "tests/sverif/generated/fresh_points.tsv"
FRESH_FUNCTIONS = 31


def fresh_poly2(value: object) -> list[int]:
    """Encode a Poly2 as v low, z low, v span, z span, then the dense coefficient box."""
    result = cast("Any", value)
    cells = [
        (v, z) for v in range(-32, 32) for z in range(-12, 20) if result.coeffs[v + 32][z + 12]
    ]
    if not cells:
        return []
    vl, vh = min(c[0] for c in cells), max(c[0] for c in cells)
    zl, zh = min(c[1] for c in cells), max(c[1] for c in cells)
    coeffs = [result.coeffs[v + 32][z + 12] for v in range(vl, vh + 1) for z in range(zl, zh + 1)]
    return [vl, zl, vh - vl + 1, zh - zl + 1, *coeffs]


def fresh_value(value: object) -> list[int]:
    """Encode a result in the layout of fresh_points.tsv (exact integers, ';' between)."""
    result = cast("Any", value)
    if isinstance(value, k.LaurentPoly):
        return [result.low, *result.coeffs] if result.coeffs else []
    if isinstance(value, k.PdCode):
        out = [len(result.crossings)]
        for row, sign in zip(result.crossings, result.signs, strict=True):
            out += [*row, sign]
        return out
    if isinstance(value, k.BraidWord):
        return [result.strands, *result.letters]
    if isinstance(value, k.Poly2):
        return fresh_poly2(result)
    if isinstance(value, tuple):
        # remove_kinks: the kink-free diagram, then the count of split circles.
        return [*fresh_value(result[0]), int(result[1])]
    return [int(result)]


def fresh_call(name: str, args: list[Any]) -> list[int]:
    """Run one fresh row; Burau gives strands, then coefficient count and words per entry."""
    if name != "burau_matrix":
        return fresh_value(getattr(k, name)(*args))
    strands = args[0].strands
    out = [k.LaurentPoly(0, ())] * strands**2
    size = k.burau_matrix(args[0], out)
    got = [strands]
    for entry in out[:size]:
        got += [len(entry.coeffs), *fresh_value(entry)]
    return got


def fresh_word(text: str) -> k.BraidWord:
    """Parse a braid of the fresh file: strands, ':', letters with ',' between."""
    strands, letters = text.split(":")
    return k.BraidWord(int(strands), tuple(int(x) for x in letters.split(",") if x))


def test_fresh_points_replay() -> None:
    """Given the generated fresh points, every row of every function equals the generator value."""
    lines = [line for line in FRESH.read_text().splitlines() if not line.startswith("#")]
    columns = lines[0].split("\t")
    seen: dict[str, int] = {}
    differences = []
    for line in lines[1:]:
        row = dict(zip(columns, line.split("\t"), strict=True))
        name = row["function"]
        words = [fresh_word(w) for w in row["braid"].split("|")]
        ints = [] if row["ints"] == "-" else [int(x) for x in row["ints"].split(";")]
        if LAYOUT[name][0] == "pd":
            args: list[Any] = [k.braid_closure(words[0]), *ints]
        else:
            args = list(words)
        got = fresh_call(name, args)
        want = [] if row["o"] == "-" else [int(x) for x in row["o"].split(";")]
        seen[name] = seen.get(name, 0) + 1
        if got != want:
            differences.append(f"{name} {row['braid']}: want {want}, got {got}")
    assert not differences, f"{len(differences)} differences; first: " + "; ".join(
        differences[:MAX_REPORTED]
    )
    assert len(seen) == FRESH_FUNCTIONS
    assert {"arf_invariant", "fox_coloring_count_mod"} <= set(seen)
