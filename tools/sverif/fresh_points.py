"""Fresh oracle points for the SVERIF check (a fixture generator, like tools/oracle/).

The crate has no float, so every value is an exact integer list (the fixture format of
tests/fixtures/exact.tsv). The script loads tools/oracle/formulas.py (read only), draws braid
words that are NOT in tests/fixtures/exact.tsv (by braid text and by the PD text of the closure),
and writes tests/sverif/generated/fresh_points.tsv.

Option --upstream-src PATH names a local copy of upstream code (route X). No upstream code is
installed on this machine, so the column is `-` and the header says `upstream none`.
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


def rows_for(f: ModuleType, n: int, letters: list, crs: list) -> list:
    """Return (function, values) rows of one word."""
    comps = f.closure_component_count(n, letters)
    rows = [
        ("writhe", f.writhe(crs)),
        ("component_count", comps),
        ("exponent_sum", f.exponent_sum(letters)),
    ]
    if len(crs) > 10:
        return rows
    br = f.bracket_state_sum(crs)
    jones = f.jones_from_bracket(br, f.writhe(crs))
    rows += [("kauffman_bracket", f.laurent_list(br)), ("jones_polynomial", f.laurent_list(jones))]
    if comps == 1:
        a = f.alexander_bareiss(crs)
        rows += [
            ("alexander_polynomial", f.laurent_list(a)),
            ("conway_polynomial", f.laurent_list(f.conway_from_alexander(a))),
            ("knot_determinant", f.determinant(a)),
        ]
    return rows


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
        for mode in ("pos", "mixed", "neg"):
            word = find_word(f, n, length, mode, taken)
            if word is None:
                continue
            text, letters, crs = word
            for fn, val in rows_for(f, n, letters, crs):
                vals = val if isinstance(val, list) else [val]
                out.append((fn, text, ";".join(str(v) for v in vals)))
    date = dt.datetime.now(dt.UTC).date().isoformat()
    upstream = "none" if not args.upstream_src else "local"
    lines = [
        (f"# generator: tools/sverif/fresh_points.py {date} "
        f"mpmath {mpmath.__version__} upstream {upstream}"),
        ("# columns: function, braid (n:letters), o (exact integers, ';' between; "
        "Laurent as lowest exponent then coefficients), upstream ('-': none)"),
        "function\tbraid\to\tupstream",
    ]
    lines += [f"{fn}\t{b}\t{o}\t-" for fn, b, o in out]
    pathlib.Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    pathlib.Path(args.out).write_text("\n".join(lines) + "\n")
    print(f"{len(out)} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
