"""Generate exact fixtures for kink_count and remove_kinks (routes O and X)."""

import argparse
import importlib.util
import itertools
import pathlib
import platform
import sys
import types

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
CASES = (
    "unknot",
    "kink_1122",
    "kink_1221",
    "kink_2112",
    "kink_2211",
    "unknot_s1",
    "unknot_s1m",
    "unknot_s12",
    "unknot_s1m2",
    "unknot_s123",
    "stab_t23",
    "stab_t23m",
    "t2_3",
    "alt2",
    "split_t23_t23",
    "chain3",
    "max64",
)
CLOSED = ("t2_3", "alt2", "t3_4")


def _load(name: str) -> types.ModuleType:
    """Load an oracle module from this directory."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = _load("formulas")
G = _load("gen_fixtures")


# Route O kink: a crossing with under_out == over_in or over_out == under_in.
KINK_PAIRS = ((1, 2), (3, 0))


def remove_o(crs: list) -> tuple:
    """Route O: smooth the first kink with formulas.smooth, relabel, repeat."""
    free = 0
    crs = list(crs)
    while True:
        found = [
            x for x, c in enumerate(crs) if any(c[a] == c[b] for a, b in KINK_PAIRS)
        ]
        if not found:
            break
        rest, loops = F.smooth(crs, found[0])
        free += loops - 1
        crs = F.relabel(rest) if rest else []
    return crs, (max(free - 1, 0) if not crs else free)


def kink_tuple(t: tuple) -> int:
    """Route X: the position i where t[i] == t[i+1] (cyclic), else -1."""
    return next((i for i in range(4) if t[i] == t[(i + 1) % 4]), -1)


def remove_x(crs: list) -> tuple:
    """Route X: bare PD tuples, last kink first, merge the outer labels."""
    tuples = [F.tuple_of(c) for c in crs]
    free = 0
    while True:
        found = [x for x, t in enumerate(tuples) if kink_tuple(t) >= 0]
        if not found:
            break
        x = found[-1]
        t = tuples[x]
        i = kink_tuple(t)
        p, q = t[(i + 2) % 4], t[(i + 3) % 4]
        rest = [list(u) for k, u in enumerate(tuples) if k != x]
        if p == q:
            free += 1
        else:
            rest = [[p if v == q else v for v in u] for u in rest]
        labels = sorted(set(itertools.chain.from_iterable(rest)))
        dense = {v: k + 1 for k, v in enumerate(labels)}
        tuples = [tuple(dense[v] for v in u) for u in rest]
    if not tuples:
        return [], max(free - 1, 0)
    return F.relabel(F.validate(tuples)), free


def main() -> int:
    """Write tests/data/kinks.tsv."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    diagrams = {d.case: d for d in G.DIAGRAMS}
    cases = [(name, diagrams[name].crs) for name in CASES]
    for name in CLOSED:
        n, word = diagrams[name].braid
        cases.extend(
            (
                (f"{name}_k1", F.closure(n + 1, [*word, n])),
                (f"{name}_k2", F.closure(n + 2, [*word, n, -(n + 1)])),
            )
        )
    lines = [
        (
            "# generator: tools/oracle/gen_kinks.py 1; "
            f"Python {platform.python_version()}; sympy {F.sympy.__version__}; date {args.date}"
        ),
        "function\tcase\tpd\tbraid\tints\terror\to\tx",
    ]
    for name, crs in cases:
        o_count = sum(1 for c in crs if any(c[a] == c[b] for a, b in KINK_PAIRS))
        x_count = sum(1 for c in crs if kink_tuple(F.tuple_of(c)) >= 0)
        if o_count != x_count:
            msg = f"{name}: kink_count O {o_count} and X {x_count} differ"
            raise SystemExit(msg)
        o_crs, o_free = remove_o(crs)
        x_crs, x_free = remove_x(crs)
        o = [*G.pd_out(o_crs), o_free]
        x = [*G.pd_out(x_crs), x_free]
        if o != x:
            msg = f"{name}: remove_kinks O {o} and X {x} differ"
            raise SystemExit(msg)
        pd = G.pd_text(crs)
        for fn, ov in (("kink_count", [o_count]), ("remove_kinks", o)):
            text = ";".join(str(v) for v in ov)
            lines.append(f"{fn}\t{name}\t{pd}\t-\t-\t-\t{text}\t{text}")
    path = ROOT / "tests" / "data" / "kinks.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(lines) - 2} rows to {path.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
