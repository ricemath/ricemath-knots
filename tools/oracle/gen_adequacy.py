"""Generate state-circle and adequacy data from union-find and independent arc walks."""

import argparse
import pathlib
import platform
import runpy
import types

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
CASES = (
    "unknot", "kink_1122", "kink_1221", "t2_3", "t2_m3", "t2_2", "t3_4",
    "alt2", "alt3", "unknot_s12", "stab_t23", "split_t23_t23", "chain3", "w7",
    "rnd00", "rnd05", "max64",
)
FUNCTIONS = ("all_a_state_circles", "all_b_state_circles", "is_plus_adequate", "is_minus_adequate")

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

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    formulas = types.SimpleNamespace(**runpy.run_path(str(HERE / "formulas.py")))
    generator = types.SimpleNamespace(**runpy.run_path(str(HERE / "gen_fixtures.py")))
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
        reflected = [(d, a, b, c) for a, b, c, d in tuples]
        states = []
        for state_tuples in (tuples, reflected):
            for all_a in (True, False):
                # Route O: union label classes independently of the arc walk.
                parent = list(range(2 * len(state_tuples) + 1))
                for a, b, c, d in state_tuples:
                    pairs = ((a, b), (c, d)) if all_a else ((a, d), (b, c))
                    for first, second in pairs:
                        u, v = first, second
                        while parent[u] != u:
                            u = parent[u]
                        while parent[v] != v:
                            v = parent[v]
                        parent[u] = v
                for edge in range(1, len(parent)):
                    while parent[edge] != parent[parent[edge]]:
                        parent[edge] = parent[parent[edge]]
                circles = len(set(parent[1:])) or 1
                adequate = all(
                    parent[a] != parent[c if all_a else b] for a, b, c, _ in state_tuples
                )
                states.append((circles, adequate))
        (sa, plus), (sb, minus) = states[:2]
        xa, xb = walk_state(tuples, all_a=True), walk_state(tuples, all_a=False)
        xp = all(walk_state(tuples, all_a=True, flip=x) == xa - 1 for x in range(len(tuples)))
        xm = all(walk_state(tuples, all_a=False, flip=x) == xb - 1 for x in range(len(tuples)))
        values, walked = (sa, sb, plus, minus), (xa, xb, xp, xm)
        if values != walked:
            msg = f"{case}: O {values} differs from X {walked}"
            raise SystemExit(msg)
        assert states[2] == (sb, minus)
        assert states[3] == (sa, plus)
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
        for function, o, x in zip(FUNCTIONS, values, walked, strict=True):
            fields = (function, case, diagram.pd, "-", "-", "-", f"{o:d}", f"{x:d}")
            lines.append("\t".join(fields))
    path = ROOT / "tests" / "data" / "adequacy.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {4 * len(CASES)} rows to {path.relative_to(ROOT)}")
