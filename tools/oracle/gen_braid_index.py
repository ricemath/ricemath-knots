"""Generate exact Morton-Franks-Williams braid index bounds."""

import argparse
import importlib.util
import pathlib
import platform
import types

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def _load(name: str) -> types.ModuleType:
    """Load a sibling oracle module."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def span(poly: dict) -> int:
    """Return the v span, or zero for the zero polynomial."""
    powers = [v for v, _ in poly]
    return max(powers) - min(powers) if powers else 0


def bound(poly: dict, case: str) -> int:
    """Validate the span and return its lower bound."""
    width = span(poly)
    if width % 2:
        msg = f"odd v span for {case}: {width}"
        raise SystemExit(msg)
    return width // 2 + 1


def main() -> int:
    """Write every eligible exact row after O/X and route P checks."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    formulas = _load("formulas")
    generator = _load("gen_fixtures")
    lines = [
        (f"# generator: tools/oracle/gen_braid_index.py 1; Python {platform.python_version()}; "
         f"sympy {formulas.sympy.__version__}; date {args.date}"),
        "# O: skein recursion; X: Hecke algebra for at most five strands, mirror skein otherwise.",
        "# Exact bounds; the error rows have no values.",
        "function\tcase\tpd\tbraid\tints\terror\to\tx",
    ]
    for diagram in generator.DIAGRAMS:
        if diagram.n > generator.HOMFLY_RUN:
            continue
        poly_o = formulas.homfly_skein(diagram.crs)
        poly_x = (formulas.hecke_homfly(*diagram.braid)
                  if diagram.braid and diagram.braid[0] <= 5
                  else formulas.homfly_skein(formulas.mirror(diagram.crs)))
        o, x = bound(poly_o, diagram.case), bound(poly_x, diagram.case)
        if o != x:
            msg = f"route mismatch for {diagram.case}: {o} != {x}"
            raise SystemExit(msg)
        circles = formulas.seifert_circles(diagram.crs)
        if o > circles:
            msg = f"bound exceeds Seifert circles for {diagram.case}: {o} > {circles}"
            raise SystemExit(msg)
        if diagram.braid and o > diagram.braid[0]:
            msg = f"bound exceeds braid strands for {diagram.case}"
            raise SystemExit(msg)
        if diagram.case == "t3_4" and o != 3:
            msg = f"t3_4 bound is {o}, expected 3"
            raise SystemExit(msg)
        lines.append("\t".join(("braid_index_lower_bound", diagram.case,
                                generator.pd_text(diagram.crs),
                                generator.braid_text(*diagram.braid) if diagram.braid else "-",
                                "-", "-", str(o), str(x))))
    for case, letters in (("t2_21", [1] * 21), ("t2_25", [1] * 25)):
        crs = formulas.closure(2, letters)
        lines.append("\t".join(("braid_index_lower_bound", case, generator.pd_text(crs), "-",
                                "-", "InvalidInput:pd", "-", "-")))
    path = ROOT / "tests" / "data" / "braid_index.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(lines) - 4} braid index rows")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
