"""Generate composite Fox colouring fixtures with independent integer Smith values."""

import argparse
import importlib.util
import math
import pathlib
import platform
import sys
import types

from sympy import ZZ, Matrix
from sympy.matrices.normalforms import smith_normal_form

HERE = pathlib.Path(__file__).resolve().parent


def _load(name: str) -> types.ModuleType:
    """Load a sibling oracle without changing the isolated import path."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = _load("formulas")
G = _load("gen_fixtures")
MODULI = (2, 3, 4, 6, 8, 9, 12, 15, 25, 27, 65535)


def prime_power(rows: list, cols: int, q: int) -> int:
    """Count a kernel by minimum-valuation elimination over Z/qZ."""
    a = [[v % q for v in row] for row in rows]
    rank, count = 0, 1
    while rank < min(len(a), cols):
        entries = [(math.gcd(a[r][c], q), r, c)
                   for r in range(rank, len(a)) for c in range(rank, cols) if a[r][c]]
        if not entries:
            break
        divisor, row, col = min(entries)
        a[rank], a[row] = a[row], a[rank]
        for line in a:
            line[rank], line[col] = line[col], line[rank]
        inverse = pow(a[rank][rank] // divisor, -1, q)
        a[rank] = [v * inverse % q for v in a[rank]]
        for r in range(rank + 1, len(a)):
            factor = a[r][rank] // divisor
            a[r] = [(v - factor * w) % q for v, w in zip(a[r], a[rank], strict=True)]
        count *= divisor
        rank += 1
    return count * q ** (cols - rank)


def counts(crs: list, n: int) -> tuple[int, int]:
    """Return O (brute force or local elimination) and X (integer Smith form)."""
    if not crs:
        return n, n
    rows, cols = F.coloring_matrix(crs)
    if n ** cols <= 200000:
        oracle = F.colorings_brute(crs, n)
    else:
        oracle, remaining, p = 1, n, 2
        while remaining > 1:
            if p * p > remaining:
                p = remaining
            q = 1
            while remaining % p == 0:
                remaining //= p
                q *= p
            if q > 1:
                oracle *= prime_power(rows, cols, q)
            p += 1
    diagonal = smith_normal_form(Matrix(rows), domain=ZZ)
    nonzero = [abs(int(v)) for v in diagonal.diagonal() if v]
    independent = n ** (cols - len(nonzero)) * math.prod(math.gcd(v, n) for v in nonzero)
    if oracle != independent:
        msg = f"route mismatch for n={n}: {oracle} != {independent}"
        raise SystemExit(msg)
    return oracle, independent


def append_rows(lines: list, case: str, crs: list, n: int) -> None:
    """Append both API results, including checked count overflow."""
    o, x = counts(crs, n)
    for fn in ("fox_coloring_count_mod", "is_fox_colorable"):
        a, b = (o, x) if fn == "fox_coloring_count_mod" else (int(o > n), int(x > n))
        error = "NoValue" if a > G.U128 else "-"
        values = ("-", "-") if error != "-" else (str(a), str(b))
        lines.append("\t".join((fn, case, G.pd_text(crs), "-", str(n), error, *values)))


def main() -> None:
    """Write deterministic exact data from generated diagrams only."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    lines = [
        (f"# generator: tools/oracle/gen_coloring_mod.py 1.0; python "
         f"{platform.python_version()}; sympy {F.sympy.__version__}; date {args.date}"),
        "# Exact equality with O and X; O brute force up to 200000 assignments, else prime powers.",
        "# X: sympy integer Smith normal form; bool means count > n; errors have '-' values.",
        "\t".join(G.COLUMNS),
    ]
    cases = {"unknot", "t2_3", "alt2", "t2_5", "t3_4", "t2_2",
             "split_t23_t23", "chain3", "max64", "rnd00", "rnd01", "rnd02"}
    for d in G.DIAGRAMS:
        if d.case in cases:
            for n in MODULI:
                append_rows(lines, d.case, d.crs, n)
    hopf = [F.tuple_of(c) for c in F.closure(2, [1, 1])]
    split = F.validate([tuple(v + 4 * k for v in t) for k in range(9) for t in hopf])
    append_rows(lines, "hopf9_overflow", split, 65535)
    for n in (0, 1, 65536, 4294967295):
        lines.extend("\t".join((fn, "invalid_n", "-", "-", str(n), "InvalidInput:n", "-", "-"))
                     for fn in ("fox_coloring_count_mod", "is_fox_colorable"))
    output = HERE.parent.parent / "tests/data/coloring_mod.tsv"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(lines) - 4} rows with independent route X agreement")


if __name__ == "__main__":
    main()
