"""Generate exact Burau matrices through independent integer and sympy routes."""

import argparse
import importlib.util
import pathlib
import platform
from itertools import chain
from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent


def _load(name: str) -> ModuleType:
    """Load a sibling oracle module without changing the import path."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = _load("formulas")
G = _load("gen_fixtures")
sympy = F.sympy


def integer_matrix(n: int, word: list) -> tuple[list, bool]:
    """Multiply columns over exact integers; record any capacity failure."""
    b = [[{0: 1} if r == c else {} for c in range(n)] for r in range(n)]
    failed = False
    for letter in word:
        i = abs(letter) - 1
        power = 1 if letter > 0 else -1
        for row in b:
            left, right = row[i:i + 2]
            old = left if letter > 0 else right
            shifted = F.pmul(old, {power: 1})
            difference = F.padd(old, shifted, -1)
            total = F.padd(difference, right if letter > 0 else left)
            row[i:i + 2] = [total, shifted] if letter > 0 else [shifted, total]
            for p in (shifted, difference, total):
                failed |= bool(p) and (max(p) - min(p) >= 128
                                       or any(not -(1 << 63) <= c < (1 << 63)
                                              for c in p.values()))
    return list(chain.from_iterable(b)), failed


def symbolic_matrix(n: int, word: list) -> list:
    """Multiply full sympy letter blocks independently of the column route."""
    t = sympy.Symbol("t")
    b = sympy.eye(n)
    for letter in word:
        i = abs(letter) - 1
        g = sympy.eye(n)
        block = ([[1 - t, t], [1, 0]] if letter > 0
                 else [[0, 1], [t**-1, 1 - t**-1]])
        g[i:i + 2, i:i + 2] = sympy.Matrix(block)
        b = (b * g).applyfunc(sympy.expand)
    return [F.sympy_to_dict(p, t) for p in b]


def encode(n: int, entries: list) -> str:
    """Encode n, then each polynomial's width, low exponent and coefficients."""
    out = [n]
    for p in entries:
        values = F.laurent_list(p)
        out.extend([max(0, len(values) - 1), *values])
    return ";".join(map(str, out))


def main() -> None:
    """Write reference rows only after the two exact routes agree."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    cases = [(d.case, *d.braid) for d in G.DIAGRAMS if d.braid]
    cases += [("empty2", 2, []), ("empty16", 16, []), ("positive64", 2, [1] * 64),
              ("negative64", 16, [-15] * 64), ("mixed64", 3, [1, -2] * 32)]
    seed = 20261201
    for k in range(64):
        word = []
        for _ in range(64):
            seed = (1664525 * seed + 1013904223) % (1 << 32)
            word.append((1, -1, 2, -2)[seed >> 30])
        if integer_matrix(3, word)[1]:
            cases.append((f"capacity{k}", 3, word))
            break
    lines = [(f"# gen_burau.py version 1.0; Python {platform.python_version()}; "
             f"sympy {sympy.__version__}; date {args.date}"),
             "# O: exact integer column updates; X: sympy block products; equality required.",
             "# o/x: n; then width; and, for nonzero entries, low exponent and coefficients.",
             "function\tcase\tpd\tbraid\tints\terror\to\tx"]
    for case, n, word in cases:
        entries, failed = integer_matrix(n, word)
        x = symbolic_matrix(n, word)
        if entries != x:
            msg = f"route O/X mismatch: {case}"
            raise SystemExit(msg)
        value = "-" if failed else encode(n, entries)
        error = "NoValue" if failed else "-"
        lines.append("\t".join(["burau_matrix", case, "-", G.braid_text(n, word), "-",
                                error, value, value]))
    lines.append("burau_matrix\tout_short\t-\t2:1\t3\tInvalidInput:out\t-\t-")
    path = HERE.parent.parent / "tests" / "data" / "burau.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(cases) + 1} rows to {path.relative_to(HERE.parent.parent)}")


if __name__ == "__main__":
    main()
