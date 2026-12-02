"""Generate state-circle and adequacy data from union-find and independent arc walks."""

import argparse
import importlib.util
import pathlib
import platform
import types

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
CASES = (
    "unknot", "kink_1122", "kink_1221", "t2_3", "t2_m3", "t2_2", "t3_4",
    "alt2", "alt3", "unknot_s12", "stab_t23", "split_t23_t23", "chain3", "w7",
    "rnd00", "rnd05", "max64",
)
FUNCTIONS = ("all_a_state_circles", "all_b_state_circles", "is_plus_adequate", "is_minus_adequate")


def _load(name: str) -> types.ModuleType:
    """Load an existing oracle without changing its import path."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def union_state(tuples: list, *, all_a: bool) -> tuple[int, bool]:
    """Count label classes and test distinct smoothing arcs (route O)."""
    parent = list(range(2 * len(tuples) + 1))

    def root(edge: int) -> int:
        while parent[edge] != edge:
            edge = parent[edge]
        return edge

    for a, b, c, d in tuples:
        for u, v in (((a, b), (c, d)) if all_a else ((a, d), (b, c))):
            parent[root(u)] = root(v)
    circles = len({root(e) for e in range(1, len(parent))}) or 1
    adequate = all(root(a) != root(c if all_a else b) for a, b, c, _ in tuples)
    return circles, adequate


def walk_state(tuples: list, *, all_a: bool, flip: int = -1) -> int:
    """Follow smoothing ports and opposite arc ends to count cycles (route X)."""
    ends: dict = {}
    smoothing = {}
    for x, crossing in enumerate(tuples):
        partners = (1, 0, 3, 2) if all_a != (x == flip) else (3, 2, 1, 0)
        for port, label in enumerate(crossing):
            end = 4 * x + port
            ends.setdefault(label, []).append(end)
            smoothing[end] = 4 * x + partners[port]
    arcs = {}
    for first, second in ends.values():
        arcs[first], arcs[second] = second, first
    used = set()
    circles = 0
    for start in smoothing:
        if start in used:
            continue
        circles += 1
        end = start
        while end not in used:
            used.add(end)
            other = smoothing[end]
            used.add(other)
            end = arcs[other]
    return circles or 1


def check_properties(formulas: types.ModuleType, diagram: object, values: tuple) -> None:
    """Check mirror symmetry, torus adequacy, and bracket degree bounds before writing."""
    sa, sb, plus, minus = values
    tuples = [formulas.tuple_of(c) for c in diagram.crs]
    reflected = [(d, a, b, c) for a, b, c, d in tuples]
    assert union_state(reflected, all_a=True) == (sb, minus)
    assert union_state(reflected, all_a=False) == (sa, plus)
    if diagram.case.startswith("t2_"):
        assert plus
        assert minus
    n = len(tuples)
    if n <= 15:
        bracket = formulas.bracket_state_sum(diagram.crs)
        top, bottom = n + 2 * sa - 2, -n - 2 * sb + 2
        assert max(bracket) <= top
        assert min(bracket) >= bottom
        if plus:
            assert max(bracket) == top
            assert bracket[top] == (-1) ** (sa - 1)
        if minus:
            assert min(bracket) == bottom
            assert bracket[bottom] == (-1) ** (sb - 1)


def main() -> int:
    """Compare independent routes, then write the complete exact table."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    formulas, generator = _load("formulas"), _load("gen_fixtures")
    lines = [
        (
            "# generator: tools/oracle/gen_adequacy.py 1; "
            f"Python {platform.python_version()}; "
            f"sympy {formulas.sympy.__version__}; date {args.date}"
        ),
        "# O: label union-find; X: arc walks and single-crossing flips; exact equality.",
        "function\tcase\tpd\tbraid\tints\terror\to\tx",
    ]
    diagrams = {d.case: d for d in generator.DIAGRAMS}
    for case in CASES:
        diagram = diagrams[case]
        tuples = [formulas.tuple_of(c) for c in diagram.crs]
        sa, plus = union_state(tuples, all_a=True)
        sb, minus = union_state(tuples, all_a=False)
        xa, xb = walk_state(tuples, all_a=True), walk_state(tuples, all_a=False)
        xp = all(walk_state(tuples, all_a=True, flip=x) == xa - 1 for x in range(len(tuples)))
        xm = all(walk_state(tuples, all_a=False, flip=x) == xb - 1 for x in range(len(tuples)))
        values, walked = (sa, sb, plus, minus), (xa, xb, xp, xm)
        if values != walked:
            msg = f"{case}: O {values} differs from X {walked}"
            raise SystemExit(msg)
        check_properties(formulas, diagram, values)
        for function, o, x in zip(FUNCTIONS, values, walked, strict=True):
            fields = (function, case, diagram.pd, "-", "-", "-", str(int(o)), str(int(x)))
            lines.append("\t".join(fields))
    path = ROOT / "tests" / "data" / "adequacy.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {4 * len(CASES)} rows to {path.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
