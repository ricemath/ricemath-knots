from collections.abc import Sequence
from enum import IntEnum

__version__: str
__all__ = [
    "BraidWord",
    "InvalidInputError",
    "KnotsError",
    "LaurentPoly",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "Ordering",
    "PanicError",
    "PdCode",
    "Poly2",
    "UnknownError",
    "alexander_polynomial",
    "arf_invariant",
    "braid_closure",
    "braids_equal",
    "burau_matrix",
    "conway_polynomial",
    "exponent_sum",
    "fox_coloring_count",
    "fox_coloring_count_mod",
    "handle_reduce",
    "is_fox_colorable",
    "is_tricolorable",
    "is_trivial_braid",
    "knot_determinant",
    "sigma_compare",
]

class PdCode:
    crossings: tuple[tuple[int, ...], ...]
    signs: tuple[int, ...]
    def __init__(
        self, crossings: tuple[tuple[int, ...], ...], signs: tuple[int, ...] = ()
    ) -> None: ...

class BraidWord:
    strands: int
    letters: tuple[int, ...]
    def __init__(self, strands: int, letters: tuple[int, ...]) -> None: ...

class LaurentPoly:
    low: int
    coeffs: tuple[int, ...]
    def __init__(self, low: int, coeffs: tuple[int, ...]) -> None: ...

class Poly2:
    coeffs: tuple[tuple[int, ...], ...]
    def __init__(self, coeffs: tuple[tuple[int, ...], ...]) -> None: ...

class Ordering(IntEnum):
    LESS = -1
    EQUAL = 0
    GREATER = 1

class KnotsError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float

class InvalidInputError(KnotsError, ValueError): ...
class NoValueError(KnotsError, ArithmeticError): ...
class NullPointerError(KnotsError): ...
class PanicError(KnotsError): ...
class UnknownError(KnotsError): ...
class LibraryNotFoundError(OSError): ...

def alexander_polynomial(pd: PdCode | Sequence[Sequence[int]]) -> LaurentPoly: ...
def conway_polynomial(pd: PdCode | Sequence[Sequence[int]]) -> LaurentPoly: ...
def knot_determinant(pd: PdCode | Sequence[Sequence[int]]) -> int: ...
def arf_invariant(pd: PdCode | Sequence[Sequence[int]]) -> int: ...
def braid_closure(b: BraidWord) -> PdCode: ...
def exponent_sum(b: BraidWord) -> int: ...
def fox_coloring_count(pd: PdCode | Sequence[Sequence[int]], p: int) -> int: ...
def is_tricolorable(pd: PdCode | Sequence[Sequence[int]]) -> bool: ...
def fox_coloring_count_mod(pd: PdCode | Sequence[Sequence[int]], n: int) -> int: ...
def is_fox_colorable(pd: PdCode | Sequence[Sequence[int]], n: int) -> bool: ...
def handle_reduce(b: BraidWord) -> BraidWord: ...
def is_trivial_braid(b: BraidWord) -> bool: ...
def braids_equal(a: BraidWord, b: BraidWord) -> bool: ...
def sigma_compare(a: BraidWord, b: BraidWord) -> Ordering: ...
def burau_matrix(b: BraidWord, out: list[LaurentPoly]) -> int: ...
