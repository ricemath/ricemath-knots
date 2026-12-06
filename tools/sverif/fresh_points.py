"""Fresh oracle points for the SVERIF check (a fixture generator, like tools/oracle/).

The crate has no float, so every value is an exact integer list (the fixture format of
tests/fixtures/exact.tsv). The script loads tools/oracle/formulas.py (read only), draws braid
words that are NOT in tests/fixtures/exact.tsv (by braid text and by the PD text of the closure),
and writes tests/sverif/generated/fresh_points.tsv.

Option --upstream-src PATH names a local copy of upstream code (route X). No upstream code is
installed on this machine, so the column is `-` and the header says `upstream none`.
"""

import argparse
import datetime
import importlib.util
import pathlib
import random
import sys

import mpmath

ROOT = pathlib.Path(__file__).resolve().parents[2]


def load(name: str):
    """Load a module of tools/oracle by file name."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / "oracle" / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def pd_text(crs: list) -> str:
    """The PD text of a closure: a,b,c,d per crossing, ';' between."""
    return ";".join(",".join(str(v) for v in c[:4]) for c in crs) or "-"


def fixture_inputs() -> tuple:
    """Return the braid texts and PD texts that the fixture already holds."""
    braids, pds = set(), set()
    for line in (ROOT / "tests" / "fixtures" / "exact.tsv").read_text().splitlines():
        if line.startswith("#") or line.startswith("function"):
            continue
        cols = line.split("\t")
        pds.add(cols[2])
        braids.update(cols[3].split("|"))
    return braids, pds


def main() -> int:
    """Write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    args = ap.parse_args()
    f = load("formulas")
    fx_braids, fx_pds = fixture_inputs()
    rng = random.Random(20261206)
    # Strand counts 2 to 4, lengths 3 to 9 (inside the range), plus 10 (near the 12-crossing
    # bracket cost) and a sign change regime: all-positive, mixed, all-negative.
    plans = [(2, 3), (2, 5), (3, 4), (3, 6), (4, 6), (4, 8), (3, 9), (2, 9), (5, 8), (4, 10)]
    out, seen = [], set()
    for n, length in plans:
        for sign_mode in ("pos", "mixed", "neg"):
            for _ in range(60):
                letters = [rng.randint(1, n - 1) for _ in range(length)]
                if sign_mode == "neg":
                    letters = [-x for x in letters]
                elif sign_mode == "mixed":
                    letters = [x if rng.random() < 0.5 else -x for x in letters]
                text = f.braid_text(n, letters) if hasattr(f, "braid_text") else f"{n}:" + ",".join(map(str, letters))
                try:
                    crs = f.closure(n, letters)
                except Exception:
                    continue
                if text in fx_braids or pd_text(crs) in fx_pds or text in seen:
                    continue
                seen.add(text)
                comps = f.closure_component_count(n, letters)
                rows = [
                    ("writhe", f.writhe(crs)),
                    ("component_count", comps),
                    ("exponent_sum", f.exponent_sum(letters)),
                ]
                if len(crs) <= 10:
                    br = f.bracket_state_sum(crs)
                    rows.append(("kauffman_bracket", f.laurent_list(br)))
                    rows.append(("jones_polynomial", f.laurent_list(f.jones_from_bracket(br, f.writhe(crs)))))
                if comps == 1 and len(crs) <= 10:
                    a = f.alexander_bareiss(crs)
                    rows.append(("alexander_polynomial", f.laurent_list(a)))
                    rows.append(("conway_polynomial", f.laurent_list(f.conway_from_alexander(a))))
                    rows.append(("knot_determinant", f.determinant(a)))
                for fn, val in rows:
                    vals = val if isinstance(val, list) else [val]
                    out.append((fn, text, ";".join(str(v) for v in vals)))
                break
    date = datetime.date.today().isoformat()
    upstream = "none" if not args.upstream_src else "local"
    lines = [
        f"# generator: tools/sverif/fresh_points.py {date} mpmath {mpmath.__version__} upstream {upstream}",
        "# columns: function, braid (n:letters), o (exact integers, ';' between; Laurent as lowest exponent then coefficients), upstream ('-': none)",
        "function\tbraid\to\tupstream",
    ]
    lines += [f"{fn}\t{b}\t{o}\t-" for fn, b, o in out]
    pathlib.Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    pathlib.Path(args.out).write_text("\n".join(lines) + "\n")
    print(f"{len(out)} rows")
    return 0


if __name__ == "__main__":
    sys.exit(main())
