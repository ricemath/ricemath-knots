"""Generate exact Arf invariant fixtures from the independent Alexander routes."""

import argparse
import importlib.util
import pathlib
import platform
import types

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def _load(name: str) -> types.ModuleType:
    """Load an oracle module from this directory."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main() -> int:
    """Write exact O and X values for knots of at most 20 crossings."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    formulas = _load("formulas")
    generator = _load("gen_fixtures")
    path = ROOT / "tests" / "data" / "arf.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    lines = [
        (
            "# generator: tools/oracle/gen_arf.py 1; "
            f"Python {platform.python_version()}; "
            f"sympy {formulas.sympy.__version__}; date {args.date}"
        ),
        "function\tcase\tpd\tbraid\tints\terror\to\tx",
    ]
    count = 0
    for diagram in generator.DIAGRAMS:
        if len(diagram.crs) > 20 or diagram.comps != 1:
            continue
        delta_o = formulas.alexander_bareiss(diagram.crs)
        conway = formulas.conway_from_alexander(delta_o)
        o = conway.get(2, 0) % 2
        determinant = formulas.determinant(delta_o) % 8
        if determinant not in (1, 3, 5, 7):
            msg = f"unexpected Levine residue for {diagram.case}: {determinant}"
            raise SystemExit(msg)
        x = 0 if determinant in (1, 7) else 1
        if o != x:
            msg = f"{diagram.case}: route O {o} and Levine X {x} differ"
            raise SystemExit(msg)
        delta_x = formulas.alexander_sympy(diagram.crs)
        x_determinant = formulas.determinant(delta_x) % 8
        x = 0 if x_determinant in (1, 7) else 1
        if o != x:
            msg = f"{diagram.case}: route O {o} and Levine X {x} differ"
            raise SystemExit(msg)
        fields = ["arf_invariant", diagram.case, generator.pd_text(diagram.crs),
                  generator.braid_text(*diagram.braid) if diagram.braid else "-", "-", "-",
                  str(o), str(x)]
        lines.append("\t".join(fields))
        count += 1
    for case, crossings, error in (
        ("t2_2", formulas.closure(2, [1, 1]), "InvalidInput:pd"),
        ("t2_21", formulas.closure(2, [1] * 21), "InvalidInput:pd"),
    ):
        fields = [
            "arf_invariant",
            case,
            generator.pd_text(crossings),
            "-",
            "-",
            error,
            "-",
            "-",
        ]
        lines.append("\t".join(fields))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {count} knot rows and 2 error rows to {path.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
