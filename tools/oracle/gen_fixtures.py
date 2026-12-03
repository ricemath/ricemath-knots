"""Write the fixtures of ricemath-knots and their MANIFEST.

Run from the repository root with a Python that has sympy:

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/exact.tsv (every result is an exact integer list) and
tests/fixtures/MANIFEST. Stops (exit 1) when route S or route X differs from route O, or when
a property check of route P fails. Every diagram is made here from a braid word or written
as a small PD code; no knot table is read.
"""

import argparse
import hashlib
import importlib.util
import itertools
import pathlib
import platform
import random
import sys
import types
from dataclasses import dataclass
from typing import NoReturn

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "case", "pd", "braid", "ints", "error", "o", "x"]
MAX_CROSSINGS = 64
BRACKET_LIMIT = 24
ALEXANDER_LIMIT = 20
HOMFLY_LIMIT = 20
BRACKET_RUN = 15
HOMFLY_RUN = 15
U128 = (1 << 128) - 1
WORK_CAP = 4096
PRIMES = [2, 3, 5, 7, 11, 13]
BIG_PRIME = 65521


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = _load("formulas")


class SeededRandom(random.Random):
    """Seeded generator of test inputs (deterministic, never used for secrets)."""


RNG = SeededRandom(20261201)  # a seeded generator of test inputs


@dataclass
class Row:
    """One fixture row."""

    fn: str
    case: str
    pd: str
    braid: str
    ints: str
    error: str
    o: list
    x: list | None


ROWS: list = []
COUNT = {"s": 0, "x": 0, "p": 0}


def fail(msg: str) -> NoReturn:
    """Stop the generator."""
    raise SystemExit(msg)


def check(fn: str, case: str, o: object, s: object = None, x: object = None) -> None:
    """Stop when route S or route X (where given) differs from route O."""
    if s is not None:
        COUNT["s"] += 1
        if s != o:
            fail(f"{fn} {case}: route O {o} and route S {s} differ")
    if x is not None:
        COUNT["x"] += 1
        if x != o:
            fail(f"{fn} {case}: route O {o} and route X {x} differ")


def prop(ok: object, what: str) -> None:
    """Run a route P check of the generator."""
    COUNT["p"] += 1
    if not ok:
        fail(f"route P: {what}")


def add(fn: str, case: str, pd: str, braid: str, o: list, **opts: str | list | None) -> None:
    """Add a value row; the options are ints (str, default "-") and x (list or None)."""
    ROWS.append(Row(fn, case, pd, braid, opts.get("ints", "-"), "-", o, opts.get("x")))


def add_error(fn: str, case: str, pd: str, braid: str, error: str, *ints: str) -> None:
    """Add an error row (NoValue or InvalidInput:<name>); ints is an optional field."""
    ROWS.append(Row(fn, case, pd, braid, ints[0] if ints else "-", error, [], None))


# ---------------------------------------------------------------- inputs


def pd_text(crs: list) -> str:
    """Return the PD field: a,b,c,d;a,b,c,d (- for no crossing)."""
    if not crs:
        return "-"
    return ";".join(",".join(str(v) for v in F.tuple_of(c)) for c in crs)


def tuples_text(tuples: list) -> str:
    """Return the PD field of raw tuples."""
    if not tuples:
        return "-"
    return ";".join(",".join(str(v) for v in t) for t in tuples)


def braid_text(n: int, word: list) -> str:
    """Return the braid field: n:l,l,l."""
    return f"{n}:" + ",".join(str(w) for w in word)


def pd_out(crs: list) -> list:
    """Return a PdCode as the fixture integers: n, then a, b, c, d, sign per crossing."""
    out = [len(crs)]
    for c in crs:
        out += [*F.tuple_of(c), 1 if c[4] else -1]
    return out


def torus(p: int, q: int) -> tuple:
    """Return the braid of the torus link T(p, q) (p strands); q < 0 gives the mirror."""
    s = 1 if q > 0 else -1
    return p, [s * i for i in range(1, p)] * abs(q)


def random_word(n: int, length: int, rng: random.Random = RNG) -> list:
    """Return a seeded random braid word."""
    return [rng.choice([1, -1]) * rng.randint(1, n - 1) for _ in range(length)]


def braid_cases() -> list:
    """(case, strands, word, torus (p, q) or None) of every diagram made from a braid."""
    out = []
    for q in (3, 5, 7, 9, 11, -3, -5, 2, -2, 4, 6):
        n, w = torus(2, q)
        out.append((f"t2_{q}".replace("-", "m"), n, w, (2, q) if q > 0 and q % 2 else None))
    for p, q in ((3, 4), (3, 5), (3, 7), (4, 5), (3, -4), (3, 3)):
        n, w = torus(p, q)
        out.append((f"t{p}_{q}".replace("-", "m"), n, w, (p, q) if q > 0 and p != q else None))
    out.extend((f"alt{k}", 3, [1, -2] * k, None) for k in (1, 2, 3, 4, 5))
    out += [
        ("unknot_s1", 2, [1], None),
        ("unknot_s1m", 2, [-1], None),
        ("unknot_s12", 3, [1, 2], None),
        ("unknot_s1m2", 3, [1, -2], None),
        ("unknot_s123", 4, [1, 2, 3], None),
        ("w6", 3, [1, 1, 1, 2, -1, 2], None),
        ("w7", 3, [1, 1, 1, 1, 1, 2, -1, 2], None),
        ("split_t23_t23", 4, [1, 1, 1, 3, 3, 3], None),
        ("stab_t23", 3, [1, 1, 1, 2], None),
        ("stab_t23m", 3, [1, 1, 1, -2], None),
        ("conj_alt2", 3, [-2, 1, -2, 1], None),
        ("chain3", 3, [1, 1, 2, 2], None),
        ("chain4", 4, [1, 1, 2, 2, 3, 3], None),
    ]
    for k in range(24):
        n = 3 + k % 3
        length = 6 + (k * 5) % 9
        while True:
            w = random_word(n, length)
            if len({abs(v) for v in w}) == n - 1:
                break
        out.append((f"rnd{k:02}", n, w, None))
    return out


def invalid_cases() -> list:
    """(case, tuples) of PD codes that PdCode::new must refuse, found by a search."""
    out = [("range", [[1, 2, 3, 4]]), ("thrice", [[1, 1, 1, 2]])]
    crs = F.closure(2, [1, 1, 1])
    t: list[list[int]] = [list(F.tuple_of(c)) for c in crs]
    swapped = [[{2: 4, 4: 2}.get(v, v) for v in c] for c in t]
    out.append(("labels", swapped))
    want = {"not planar": "nonplanar",
            "orientation is not defined by the labels and the under passes": "ambiguous"}
    found: dict = {}
    for n in (1, 2):
        labels = list(range(1, 2 * n + 1)) * 2
        for perm in sorted(set(_perms(labels))):
            tuples = [list(perm[4 * i: 4 * i + 4]) for i in range(n)]
            try:
                F.validate(tuples)
            except F.InvalidError as e:
                name = want.get(str(e))
                if name and name not in found:
                    found[name] = tuples
    for name in ("nonplanar", "ambiguous"):
        if name not in found:
            fail(f"no invalid PD code of kind {name}")
        out.append((name, found[name]))
    for name, tuples in out:
        try:
            F.validate(tuples)
        except F.InvalidError:
            continue
        fail(f"the invalid PD code {name} is valid")
    return out


def _perms(labels: list) -> list:
    """Return all orderings of a short label list (n <= 2: at most 8 labels)."""
    return list(itertools.permutations(labels))


def big_closure(n: int, length: int) -> list:
    """Return a closure of a long random word, built without the length check of BraidWord::new."""
    while True:
        w = random_word(n, length)
        if len({abs(v) for v in w}) == n - 1:
            break
    cur = list(range(1, n + 1))
    first = list(cur)
    fresh = n + 1
    crs = []
    for v in w:
        i = abs(v) - 1
        a_in, b_in = cur[i], cur[i + 1]
        a_out, b_out = fresh, fresh + 1
        fresh += 2
        cur[i + 1], cur[i] = a_out, b_out
        pos = v > 0
        crs.append((b_in, b_out, a_in, a_out, pos) if pos else (a_in, a_out, b_in, b_out, pos))
    alias = {cur[p]: first[p] for p in range(n)}
    crs = [tuple(alias.get(v, v) if k < 4 else v for k, v in enumerate(c)) for c in crs]
    return F.relabel(crs)


# ---------------------------------------------------------------- diagrams


@dataclass
class Diagram:
    """A valid diagram of the fixtures."""

    case: str
    crs: list
    braid: tuple | None
    torus: tuple | None

    @property
    def pd(self) -> str:
        """The PD field."""
        return pd_text(self.crs)

    @property
    def n(self) -> int:
        """The crossing count."""
        return len(self.crs)

    @property
    def comps(self) -> int:
        """The component count."""
        return len(F.components(self.crs)) if self.crs else 1


def diagrams() -> list:
    """Every valid diagram, each checked by PdCode::new rules (route S of the signs)."""
    out = [Diagram("unknot", [], None, None)]
    for t in ([[1, 1, 2, 2]], [[1, 2, 2, 1]], [[2, 1, 1, 2]], [[2, 2, 1, 1]]):
        crs = F.validate(t)
        out.append(Diagram("kink_" + "".join(str(v) for v in t[0]), crs, None, None))
    for case, n, w, tq in braid_cases():
        crs = F.closure(n, w)
        try:
            again = F.validate([F.tuple_of(c) for c in crs])
        except F.InvalidError as e:
            print(f"diagram {case} skipped: {e}")
            continue
        check("closure_signs", case, [c[4] for c in crs], [c[4] for c in again])
        out.append(Diagram(case, crs, (n, w), tq))
    out.append(Diagram("max64", big_closure(5, 64), None, None))
    out.append(Diagram("t2_21", F.closure(2, [1] * 21), (2, [1] * 21), None))
    out.append(Diagram("t2_25", F.closure(2, [1] * 25), (2, [1] * 25), None))
    return out


DIAGRAMS = diagrams()
INVALID = invalid_cases()
OVER = big_closure(5, MAX_CROSSINGS + 1)


def dense_diagrams(density: int) -> None:
    """Fill the discrete braid input space without advancing the baseline random stream."""
    rng = SeededRandom(20261202)
    seen = {(d.braid[0], tuple(d.braid[1])) for d in DIAGRAMS if d.braid}
    target = (density - 1) * len(DIAGRAMS)
    added = 0
    for p, qs in ((2, (3, 5, 7, 9, 11, -3, -5, 2, -2, 4, 6)),
                  (3, (4, 5, 7, -4, 3))):
        missing = [q for q in range(min(qs), max(qs) + 1) if q and q not in qs]
        for q in missing[:(density - 1) * len(qs)]:
            n, w = torus(p, q)
            crs = F.closure(n, w)
            try:
                again = F.validate([F.tuple_of(c) for c in crs])
            except F.InvalidError:
                continue
            case = f"t{p}_{q}".replace("-", "m")
            check("closure_signs", case, [c[4] for c in crs], [c[4] for c in again])
            # The closed-form helper requires distinct numerator exponents (q > 1).
            tq = (p, q) if q > 1 and q % p else None
            DIAGRAMS.append(Diagram(case, crs, (n, w), tq))
            seen.add((n, tuple(w)))
            added += 1
    while added < target:
        n = 3 + added % 3
        length = 6 + (added * 5) % 9
        w = random_word(n, length, rng)
        key = (n, tuple(w))
        if key in seen or len({abs(v) for v in w}) != n - 1:
            continue
        seen.add(key)
        crs = F.closure(n, w)
        try:
            again = F.validate([F.tuple_of(c) for c in crs])
        except F.InvalidError:
            continue
        case = f"dense{added:05}"
        check("closure_signs", case, [c[4] for c in crs], [c[4] for c in again])
        DIAGRAMS.append(Diagram(case, crs, (n, w), None))
        added += 1


def pd_errors(fn: str, ints: str = "-") -> None:
    """Add the rows of the PD codes that PdCode::new refuses."""
    for case, t in INVALID:
        add_error(fn, case, tuples_text(t), "-", "InvalidInput:crossings", ints)
    add_error(fn, "over64", pd_text(OVER), "-", "InvalidInput:crossings", ints)


# ---------------------------------------------------------------- seed rows


def diagram_rows() -> None:
    """component_count, writhe and linking_number."""
    for d in DIAGRAMS:
        c = d.comps
        s = F.closure_component_count(*d.braid) if d.braid else None
        check("component_count", d.case, c, s)
        add("component_count", d.case, d.pd, "-", [c])
        w = F.writhe(d.crs)
        s = F.exponent_sum(d.braid[1]) if d.braid else None
        check("writhe", d.case, w, s)
        add("writhe", d.case, d.pd, "-", [w])
        if c > 1:
            for i in range(c):
                for j in range(c):
                    if i != j:
                        lk = F.linking_number(d.crs, i, j)
                        check("linking_number", d.case, lk, F.linking_number(d.crs, j, i))
                        add("linking_number", d.case, d.pd, "-", [lk], ints=f"{i};{j}")
            add_error("linking_number", d.case, d.pd, "-", "InvalidInput:j", "0;0")
            add_error("linking_number", d.case, d.pd, "-", "InvalidInput:i", f"{c};0")
            add_error("linking_number", d.case, d.pd, "-", "InvalidInput:j", f"0;{c}")
    for fn in ("component_count", "writhe"):
        pd_errors(fn)
    pd_errors("linking_number", "0;1")


def braid_rows() -> None:
    """braid_closure and exponent_sum, with the errors of BraidWord::new."""
    for d in DIAGRAMS:
        if d.braid is None:
            continue
        n, w = d.braid
        if len(w) > MAX_CROSSINGS:
            continue
        add("braid_closure", d.case, "-", braid_text(n, w), pd_out(d.crs))
        add("exponent_sum", d.case, "-", braid_text(n, w), [F.exponent_sum(w)])
    for case, n, w in (("empty", 2, []), ("untouched", 3, [1, 1]), ("split_free", 4, [1, 2, 1])):
        add_error("braid_closure", case, "-", braid_text(n, w), "InvalidInput:b")
        add("exponent_sum", case, "-", braid_text(n, w), [F.exponent_sum(w)])
    bad = (("one_strand", 1, [], "strands"), ("seventeen", 17, [1], "strands"),
           ("zero_letter", 3, [1, 0], "letters"), ("big_letter", 3, [1, 3], "letters"),
           ("long", 3, [1, 2] * 32 + [1], "letters"))
    for case, n, w, name in bad:
        for fn in ("braid_closure", "exponent_sum"):
            add_error(fn, case, "-", braid_text(n, w), f"InvalidInput:{name}")
    n, w = 16, list(range(1, 16)) * 4 + [1, 2, 3, 4]
    crs = F.closure(n, w)
    add("braid_closure", "len64_s16", "-", braid_text(n, w), pd_out(crs))
    add("exponent_sum", "len64_s16", "-", braid_text(n, w), [F.exponent_sum(w)])


# ---------------------------------------------------------------- row functions


def bracket_rows() -> None:
    """kauffman_bracket and jones_polynomial."""
    for d in DIAGRAMS:
        if d.n > BRACKET_LIMIT:
            for fn in ("kauffman_bracket", "jones_polynomial"):
                add_error(fn, d.case, d.pd, "-", "InvalidInput:pd")
            continue
        if d.n > BRACKET_RUN:
            continue
        br = F.bracket_state_sum(d.crs)
        s = F.bracket_tl(*d.braid) if d.braid else None
        check("kauffman_bracket", d.case, br, s)
        jo = F.jones_from_bracket(br, F.writhe(d.crs))
        if d.torus:
            prop(jo == F.jones_torus(*d.torus), f"Jones of torus {d.case}")
        add("kauffman_bracket", d.case, d.pd, "-", F.laurent_list(br))
        add("jones_polynomial", d.case, d.pd, "-", F.laurent_list(jo))
    for fn in ("kauffman_bracket", "jones_polynomial"):
        pd_errors(fn)


def alexander_rows() -> None:
    """alexander_polynomial, conway_polynomial and knot_determinant."""
    fns = ("alexander_polynomial", "conway_polynomial", "knot_determinant")
    for d in DIAGRAMS:
        if d.comps != 1 or d.n > ALEXANDER_LIMIT:
            for fn in fns:
                add_error(fn, d.case, d.pd, "-", "InvalidInput:pd")
            continue
        a = F.alexander_bareiss(d.crs)
        x = F.alexander_sympy(d.crs)
        s = F.alexander_burau(*d.braid) if d.braid and d.braid[0] <= 5 else None
        check("alexander_polynomial", d.case, a, s, x)
        if d.torus:
            prop(a == F.alexander_torus(*d.torus), f"Alexander of torus {d.case}")
        conway = F.conway_from_alexander(a)
        det = F.determinant(a)
        check("knot_determinant", d.case, det, F.coloring_det(d.crs) if d.crs else 1)
        add(fns[0], d.case, d.pd, "-", F.laurent_list(a), x=F.laurent_list(x))
        add(fns[1], d.case, d.pd, "-", F.laurent_list(conway))
        add(fns[2], d.case, d.pd, "-", [det])
        CONWAY[d.case] = conway
    for fn in fns:
        pd_errors(fn)


CONWAY: dict = {}
JONES: dict = {}


def homfly_rows() -> None:
    """homfly_polynomial, with the specialisations to Jones and Conway as route P."""
    for d in DIAGRAMS:
        if d.n > HOMFLY_LIMIT:
            add_error("homfly_polynomial", d.case, d.pd, "-", "InvalidInput:pd")
            continue
        if d.n > HOMFLY_RUN:
            continue
        p = F.homfly_skein(d.crs)
        s = F.hecke_homfly(*d.braid) if d.braid and d.braid[0] <= 5 else None
        check("homfly_polynomial", d.case, p, s)
        if d.n <= BRACKET_RUN:
            jo = F.jones_from_bracket(F.bracket_state_sum(d.crs), F.writhe(d.crs))
            prop(F.jones_from_homfly(p) == jo, f"HOMFLY to Jones {d.case}")
        if d.case in CONWAY:
            prop(F.conway_from_homfly(p) == CONWAY[d.case], f"HOMFLY to Conway {d.case}")
        add("homfly_polynomial", d.case, d.pd, "-", F.poly2_list(p))
    pd_errors("homfly_polynomial")


def coloring_rows() -> None:
    """fox_coloring_count and is_tricolorable."""
    for d in DIAGRAMS:
        if d.n > 40:
            continue
        for p in PRIMES:
            c = F.colorings_count(d.crs, p)
            arcs = F.arcs(d.crs)[1] if d.crs else 1
            s = F.colorings_brute(d.crs, p) if d.crs and p ** arcs <= 20000 else None
            x = F.colorings_sympy(d.crs, p) if d.crs else None
            check("fox_coloring_count", d.case, c, s, x)
            xs = None if x is None else [x]
            add("fox_coloring_count", d.case, d.pd, "-", [c], ints=str(p), x=xs)
        t = F.colorings_count(d.crs, 3) > 3
        add("is_tricolorable", d.case, d.pd, "-", [int(t)])
    big = next(d for d in DIAGRAMS if d.case == "chain4")
    for case, p in (("p1", 1), ("p4", 4), ("p65537", 65537), ("p_u32_max", 4294967295), ("p0", 0)):
        add_error("fox_coloring_count", case, big.pd, "-", "InvalidInput:p", str(p))
    hopf8 = F.closure(16, [1, 1, 3, 3, 5, 5, 7, 7, 9, 9, 11, 11, 13, 13, 15, 15])
    hopf = [F.tuple_of(c) for c in F.closure(2, [1, 1])]
    hopf9 = F.validate([tuple(v + 4 * k for v in t) for k in range(9) for t in hopf])
    c = F.colorings_count(hopf9, BIG_PRIME)
    if c > U128:
        add_error("fox_coloring_count", "hopf9_big_p", pd_text(hopf9), "-", "NoValue",
                  str(BIG_PRIME))
    else:
        fail("the overflow row of fox_coloring_count does not overflow")
    add("fox_coloring_count", "hopf9", pd_text(hopf9), "-", [F.colorings_count(hopf9, 3)],
        ints="3", x=[F.colorings_sympy(hopf9, 3)])
    big_cases = (("hopf_big_p", F.closure(2, [1, 1])),
                 ("chain4_big_p", F.closure(4, [1, 1, 2, 2, 3, 3])))
    for case, d in big_cases:
        c = F.colorings_count(d, BIG_PRIME)
        prop(c <= U128, f"{case} fits u128")
        add("fox_coloring_count", case, pd_text(d), "-", [c], ints=str(BIG_PRIME),
            x=[F.colorings_sympy(d, BIG_PRIME)])
    c = F.colorings_count(hopf8, 2)
    add("fox_coloring_count", "hopf8", pd_text(hopf8), "-", [c], ints="2",
        x=[F.colorings_sympy(hopf8, 2)])
    for fn, ints in (("fox_coloring_count", "3"), ("is_tricolorable", "-")):
        pd_errors(fn, ints)


def move_rows() -> None:
    """mirror, seifert_circle_count and is_alternating."""
    for d in DIAGRAMS:
        m = F.mirror(d.crs)
        s = None
        if d.braid:
            n, w = d.braid
            s = F.closure(n, [-v for v in w])
        check("mirror", d.case, pd_out(m), pd_out(s) if s is not None else None)
        prop(F.writhe(m) == -F.writhe(d.crs), f"mirror writhe {d.case}")
        add("mirror", d.case, d.pd, "-", pd_out(m))
        sc = F.seifert_circles(d.crs)
        check("seifert_circle_count", d.case, sc, d.braid[0] if d.braid else None)
        add("seifert_circle_count", d.case, d.pd, "-", [sc])
        al = F.is_alternating(d.crs)
        check("is_alternating", d.case, al, F.is_alternating_walk(d.crs))
        add("is_alternating", d.case, d.pd, "-", [int(al)])
    for fn in ("mirror", "seifert_circle_count", "is_alternating"):
        pd_errors(fn)


# ---------------------------------------------------------------- Dehornoy


def braid_words(density: int = 1) -> list:
    """(case, strands, word) of the word problem rows."""
    out = [("empty3", 3, []), ("free", 3, [1, -1]), ("t23", 2, [1, 1, 1]),
           ("relation", 3, [1, 2, 1, -2, -1, -2]), ("relation_b", 3, [2, 1, 2, -1, -2, -1]),
           ("far", 4, [1, 3, -1, -3]), ("near", 3, [1, 2, -1, -2]),
           ("garside_sq", 3, [1, 2, 1] * 2 + [-1, -2, -1] * 2), ("neg", 3, [-2, -1, 2]),
           ("pos", 4, [3, -2, 1, 2]), ("handle", 3, [1, 2, -1])]
    for k in range(36):
        n = 2 + k % 5
        length = 4 + (k * 7) % 21
        w = random_word(n, length)
        if k % 3 == 0:
            u = w[: length // 2]
            w = u + F.inverse_word(u)
        out.append((f"rnd{k:02}", n, w))
    for k in range(6):
        u = random_word(4, 6)
        v = random_word(4, 5)
        out.append((f"conj{k}", 4, u + v + F.inverse_word(u)))
        out.append((f"triv{k}", 4, u + v + F.inverse_word(v) + F.inverse_word(u)))
    rng = SeededRandom(20261203)
    seen = {(n, tuple(w)) for _, n, w in out}
    target = len(out) * density
    k = 0
    while len(out) < target:
        n = 2 + k % 5
        length = 4 + (k * 7) % 21
        w = random_word(n, length, rng)
        if k % 3 == 0:
            u = w[: length // 2]
            w = u + F.inverse_word(u)
        k += 1
        key = (n, tuple(w))
        if key not in seen:
            seen.add(key)
            out.append((f"dense{k:05}", n, w))
    return out


def long_word() -> tuple:
    """Return a 64-letter word whose reduced form passes 64 letters (a NoValue row).

    sigma_1 (sigma_2 sigma_3)^31 sigma_1^-1: the handle reduction makes 66 letters.
    """
    w = [1, *([2, 3] * 31), -1]
    r = F.handle_reduce(w, cap=WORK_CAP)
    if r is None or len(r) <= MAX_CROSSINGS:
        fail("the long word does not pass 64 letters")
    return w, r


def dehornoy_rows(density: int = 1) -> None:
    """handle_reduce, is_trivial_braid, braids_equal and sigma_compare."""
    words = braid_words(density)
    for case, n, w in words:
        bt = braid_text(n, w)
        r = F.handle_reduce(w, cap=WORK_CAP)
        r2 = F.handle_reduce(w, last_start=True, cap=WORK_CAP)
        if r is None or r2 is None:
            fail(f"handle_reduce {case}: the work passes {WORK_CAP} letters")
        prop(F.find_handle_first_end(r) is None, f"reduced form of {case} has a handle")
        check("handle_reduce", case, F.artin_action(n, r), F.artin_action(n, w))
        sg = F.sign_of_reduced(r)
        check("sigma_sign", case, sg, F.sign_of_reduced(r2))
        triv = F.artin_action(n, w) == [[j + 1] for j in range(n)]
        check("is_trivial_braid", case, int(sg == 0), int(triv))
        if len(r) <= MAX_CROSSINGS:
            add("handle_reduce", case, "-", bt, [n, *r])
        else:
            add_error("handle_reduce", case, "-", bt, "NoValue")
        add("is_trivial_braid", case, "-", bt, [int(sg == 0)])
    w, r = long_word()
    add_error("handle_reduce", "long_result", "-", braid_text(4, w), "NoValue")
    add("is_trivial_braid", "long_result", "-", braid_text(4, w), [int(not r)])
    pairs = [(words[k], words[k + 1]) for k in range(0, len(words) - 1, 2)]
    for case, n, w in words:
        if n == 3:
            pairs.append(((case, n, w), (case + "_conj", n, [1, *w, -1])))
            pairs.append(((case, n, w), (case + "_same", n, F.free_reduce(w))))
    _compare_rows(pairs)
    for fn in ("handle_reduce", "is_trivial_braid"):
        add_error(fn, "zero_letter", "-", braid_text(3, [1, 0]), "InvalidInput:letters")


def _compare_rows(pairs: list) -> None:
    """Add the braids_equal and sigma_compare rows of the word pairs."""
    for (c1, n1, w1), (c2, n2, w2) in pairs:
        case = f"{c1}|{c2}"
        bt = braid_text(n1, w1) + "|" + braid_text(n2, w2)
        if n1 != n2:
            for fn in ("braids_equal", "sigma_compare"):
                add_error(fn, case, "-", bt, "InvalidInput:b")
            continue
        q = F.inverse_word(w1) + w2
        r = F.handle_reduce(q, cap=WORK_CAP)
        r2 = F.handle_reduce(q, last_start=True, cap=WORK_CAP)
        if r is None or r2 is None:
            fail(f"sigma_compare {case}: the work passes {WORK_CAP} letters")
        sg = F.sign_of_reduced(r)
        check("sigma_compare", case, sg, F.sign_of_reduced(r2))
        eq = F.artin_action(n1, w1) == F.artin_action(n2, w2)
        check("braids_equal", case, int(sg == 0), int(eq))
        add("braids_equal", case, "-", bt, [int(eq)])
        add("sigma_compare", case, "-", bt, [-sg])


# ---------------------------------------------------------------- output


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(date: str, out: pathlib.Path = FIX, density: int = 1) -> pathlib.Path:
    """Write exact.tsv."""
    lines = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python "
         f"{platform.python_version()}; sympy {F.sympy.__version__}; date {date}"),
        f"# file: exact values of every function of the plan; {len(ROWS)} rows",
        ("# pd: the PD code a,b,c,d;a,b,c,d ('-': no crossing, the unknot); braid: strands:"
         "letters ('|' between two braids; '-': none); ints: the integer arguments (';' between "
         "them, '-': none); case: the name of the input"),
        ("# error: '-' (a value), NoValue or InvalidInput:<name>; o: the route O values, exact "
         "integers (';' between them): a Laurent polynomial as its lowest exponent, then its "
         "coefficients from there up; a HOMFLY-PT polynomial as vlo;zlo;vn;zn and the "
         "coefficients row-major (v outer); a PD code as n, then a;b;c;d;sign per crossing; a "
         "braid word as strands, then the letters; a bool as 0 or 1; an ordering as -1, 0 or 1"),
        ("# route O check: the result equals o exactly. Route S (a second method in Python "
         f"integers or sympy) equals o in every row where it ran ({COUNT['s']} checks); route P "
         f"checks of the generator: {COUNT['p']}"),
        ("# x (route X): sympy determinant (berkowitz) of the Alexander minor and sympy "
         "DomainMatrix rank over GF(p) ('-': none); it equals o"),
        "\t".join(COLUMNS),
    ]
    if density > 1:
        lines.insert(2, f"# density: {density}; discrete braid samples; exact equality unchanged")
    for r in ROWS:
        o = ";".join(str(v) for v in r.o) if r.o else "-"
        x = ";".join(str(v) for v in r.x) if r.x else "-"
        lines.append(f"{r.fn}\t{r.case}\t{r.pd}\t{r.braid}\t{r.ints}\t{r.error}\t{o}\t{x}")
    path = out / "exact.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return path


def main() -> int:
    """Generate the fixtures."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=1)
    ap.add_argument("--out", type=pathlib.Path)
    args = ap.parse_args()
    if args.density < 1:
        ap.error("--density must be a positive integer")
    if args.density > 1 and args.out is None:
        ap.error("--out is required when --density is greater than 1")
    out = (args.out or FIX).resolve()
    if args.density > 1 and (out == FIX.resolve() or FIX.resolve() in out.parents):
        ap.error("dense output must be outside tests/fixtures/")
    date = args.date
    dense_diagrams(args.density)
    for f in (diagram_rows, braid_rows, bracket_rows, alexander_rows, homfly_rows,
              coloring_rows, move_rows):
        f()
    dehornoy_rows(args.density)
    out.mkdir(parents=True, exist_ok=True)
    path = write(date, out, args.density)
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.")]
    fixture_name = f"tests/fixtures/{path.name}" if out == FIX.resolve() else str(path)
    manifest.append(f"{sha(path)}  {len(ROWS)}  {fixture_name}")
    manifest += [f"{sha(ROOT / s)}  0  {s}" for s in SOURCES]
    (out / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    per: dict = {}
    for r in ROWS:
        per[r.fn] = per.get(r.fn, 0) + 1
    print(f"rows {len(ROWS)}; route S checks {COUNT['s']}, route X checks {COUNT['x']}, "
          f"route P checks {COUNT['p']}")
    for fn in sorted(per):
        errs = sum(1 for r in ROWS if r.fn == fn and r.error != "-")
        print(f"  {fn} {per[fn]} {errs}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
