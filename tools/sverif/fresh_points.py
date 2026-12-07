"""Generate fresh exact-integer oracle points for SVERIF.

Load tools/oracle/formulas.py read only; exclude fixture braid and PD inputs.
Write tests/sverif/generated/fresh_points.tsv using deterministic SHA-256 sampling.
Option --upstream-src names a local upstream copy; absent comparisons use '-'.
"""

import argparse
import datetime as dt
import hashlib
import importlib.util
import pathlib
import sys
from types import ModuleType

import mpmath

ROOT = pathlib.Path(__file__).resolve().parents[2]
PLANS = [(2, 3), (2, 5), (3, 4), (3, 6), (4, 6), (4, 8), (3, 9), (2, 9), (5, 8), (4, 10)]


def load(name: str) -> ModuleType:
    """Load a module of tools/oracle by file name."""
    path = ROOT / "tools" / "oracle" / f"{name}.py"
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ImportError(str(path))
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def pd_text(crs: list) -> str:
    """Return the PD text of a closure: a,b,c,d per crossing, ';' between."""
    return ";".join(",".join(str(v) for v in c[:4]) for c in crs) or "-"


def fixture_inputs() -> tuple:
    """Return the braid texts and PD texts that the fixture already holds."""
    braids, pds = set(), set()
    for line in (ROOT / "tests" / "fixtures" / "exact.tsv").read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        cols = line.split("\t")
        pds.add(cols[2])
        braids.update(cols[3].split("|"))
    return braids, pds


def draw(n: int, length: int, mode: str, attempt: int) -> list:
    """Draw one braid word of the given sign regime."""
    seed = f"20261206:{n}:{length}:{mode}:{attempt}".encode()
    digest = hashlib.sha256(seed).digest()
    letters = [1 + digest[i] % (n - 1) for i in range(length)]
    if mode == "neg":
        return [-x for x in letters]
    if mode == "mixed":
        return [x if digest[length + i] % 2 else -x for i, x in enumerate(letters)]
    return letters


def try_closure(f: ModuleType, n: int, letters: list) -> list | None:
    """Return the closure crossings, or None when the oracle rejects the word."""
    try:
        return f.closure(n, letters)
    except f.InvalidError:
        return None


def pd_out(f: ModuleType, crs: list) -> list:
    """Return a PdCode as integers: n, then a, b, c, d, sign per crossing."""
    out = [len(crs)]
    for c in crs:
        out += [*f.tuple_of(c), 1 if c[4] else -1]
    return out


def rows_for(f: ModuleType, n: int, letters: list, crs: list) -> list:
    """Return (function, ints, values) rows of one word."""
    comps = f.closure_component_count(n, letters)
    rows = [
        ("writhe", "-", f.writhe(crs)),
        ("component_count", "-", comps),
        ("exponent_sum", "-", f.exponent_sum(letters)),
        ("braid_closure", "-", pd_out(f, crs)),
        ("mirror", "-", pd_out(f, f.mirror(crs))),
        ("seifert_circle_count", "-", f.seifert_circles(crs)),
        ("is_alternating", "-", int(f.is_alternating(crs))),
        ("is_tricolorable", "-", int(f.colorings_count(crs, 3) > 3)),
    ]
    rows += [("fox_coloring_count", str(p), f.colorings_count(crs, p)) for p in (3, 5)]
    rows += [("fox_coloring_count_mod", "3", f.colorings_count(crs, 3))]
    if comps >= 2:
        rows.append(("linking_number", "0;1", f.linking_number(crs, 0, 1)))
    r = f.handle_reduce(letters, cap=4096)
    if r is not None:
        rows.append(("is_trivial_braid", "-", int(f.sign_of_reduced(r) == 0)))
        if len(r) <= 64:
            rows.append(("handle_reduce", "-", [n, *r]))
    if len(crs) > 10:
        return rows
    br = f.bracket_state_sum(crs)
    jones = f.jones_from_bracket(br, f.writhe(crs))
    rows += [
        ("kauffman_bracket", "-", f.laurent_list(br)),
        ("jones_polynomial", "-", f.laurent_list(jones)),
        ("homfly_polynomial", "-", f.poly2_list(f.homfly_skein(crs))),
    ]
    if comps == 1:
        a = f.alexander_bareiss(crs)
        cw = f.conway_from_alexander(a)
        rows += [
            ("alexander_polynomial", "-", f.laurent_list(a)),
            ("conway_polynomial", "-", f.laurent_list(cw)),
            ("knot_determinant", "-", f.determinant(a)),
            ("arf_invariant", "-", cw.get(2, 0) % 2),
        ]
    return rows


def pair_rows(f: ModuleType, n: int, w1: list, w2: list) -> list:
    """Return the sigma_compare and braids_equal rows of one pair of words."""
    r = f.handle_reduce(f.inverse_word(w1) + w2, cap=4096)
    if r is None:
        return []
    sg = f.sign_of_reduced(r)
    eq = int(f.artin_action(n, w1) == f.artin_action(n, w2))
    return [("sigma_compare", "-", -sg), ("braids_equal", "-", eq)]


def find_word(
    f: ModuleType, n: int, length: int, mode: str, taken: tuple,
) -> tuple | None:
    """Find one fresh word; return (text, letters, crs) or None."""
    fx_braids, fx_pds, seen = taken
    for attempt in range(60):
        letters = draw(n, length, mode, attempt)
        text = f"{n}:" + ",".join(map(str, letters))
        crs = try_closure(f, n, letters)
        if crs is None or text in fx_braids or text in seen or pd_text(crs) in fx_pds:
            continue
        seen.add(text)
        return text, letters, crs
    return None


def main() -> int:
    """Write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    args = ap.parse_args()
    f = load("formulas")
    fx_braids, fx_pds = fixture_inputs()
    taken = (fx_braids, fx_pds, set())
    out = []
    for n, length in PLANS:
        prev = None
        for mode in ("pos", "mixed", "neg"):
            word = find_word(f, n, length, mode, taken)
            if word is None:
                continue
            text, letters, crs = word
            found = rows_for(f, n, letters, crs)
            pairs = [(text + "|" + text + ",1,-1", letters, [*letters, 1, -1])]
            if prev is not None:
                pairs.append((prev[0] + "|" + text, prev[1], letters))
            for ptext, w1, w2 in pairs:
                found += [(fn, ptext, ints, v) for fn, ints, v in pair_rows(f, n, w1, w2)]
            prev = (text, letters)
            for row in found:
                fn, btext, ints, val = row if len(row) == 4 else (row[0], text, *row[1:])
                vals = val if isinstance(val, list) else [val]
                out.append((fn, btext, ints, ";".join(str(v) for v in vals)))
    date = dt.datetime.now(dt.UTC).date().isoformat()
    upstream = "none" if not args.upstream_src else "local"
    lines = [
        (f"# generator: tools/sverif/fresh_points.py {date} "
        f"mpmath {mpmath.__version__} upstream {upstream}"),
        ("# columns: function, braid (n:letters), o (exact integers, ';' between; "
        "Laurent as lowest exponent then coefficients; HOMFLY-PT as vlo;zlo;vn;zn then "
        "coefficients; PD as n then a;b;c;d;sign per crossing; braid as strands then letters; "
        "bool as 0 or 1; ordering as -1, 0 or 1), ints (integer arguments, '-': none), "
        "upstream ('-': none); braid pairs have '|' between the two words"),
        "function\tbraid\tints\to\tupstream",
    ]
    lines += [f"{fn}\t{b}\t{i}\t{o}\t-" for fn, b, i, o in out]
    pathlib.Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    pathlib.Path(args.out).write_text("\n".join(lines) + "\n")
    print(f"{len(out)} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
