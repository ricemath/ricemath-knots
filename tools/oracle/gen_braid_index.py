"""Generate exact braid-index lower-bound fixtures from the HOMFLY v span."""

import argparse
import importlib.util
import pathlib
import platform
import types

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        message = f"cannot load {name}.py"
        raise SystemExit(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def span(poly: dict) -> int:
    """Return the difference between the highest and lowest v exponents."""
    powers = [v for v, _ in poly]
    return max(powers) - min(powers)


def main() -> int:
    """Write exact O and X lower bounds for eligible diagrams."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    formulas = _load("formulas")
    generator = _load("gen_fixtures")
    path = ROOT / "tests" / "data" / "braid_index.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    lines = [
        (f"# generator: tools/oracle/gen_braid_index.py 1; Python {platform.python_version()}; "
         f"sympy {formulas.sympy.__version__}; date {args.date}"),
        "function\tcase\tpd\tbraid\tints\terror\to\tx",
    ]
    count = 0
    for diagram in generator.DIAGRAMS:
        if len(diagram.crs) > generator.HOMFLY_RUN:
            continue
        o_poly = formulas.homfly_skein(diagram.crs)
        if diagram.braid and diagram.braid[0] <= 5:
            x_poly = formulas.hecke_homfly(*diagram.braid)
        else:
            x_poly = formulas.homfly_skein(formulas.mirror(diagram.crs))
        o, x = span(o_poly), span(x_poly)
        if o != x:
            message = f"{diagram.case}: route O span {o} and route X span {x} differ"
            raise SystemExit(message)
        if o % 2:
            message = f"{diagram.case}: odd HOMFLY v span {o}"
            raise SystemExit(message)
        bound = o // 2 + 1
        seifert = formulas.seifert_circles(diagram.crs)
        if bound > seifert:
            message = f"{diagram.case}: bound {bound} exceeds Seifert circles {seifert}"
            raise SystemExit(message)
        if diagram.braid and bound > diagram.braid[0]:
            message = f"{diagram.case}: bound {bound} exceeds braid strands {diagram.braid[0]}"
            raise SystemExit(message)
        fields = ["braid_index_lower_bound", diagram.case, generator.pd_text(diagram.crs),
                  generator.braid_text(*diagram.braid) if diagram.braid else "-", "-", "-",
                  str(bound), str(bound)]
        lines.append("\t".join(fields))
        count += 1
    for case, crossings in (("t2_21", formulas.closure(2, [1] * 21)),
                            ("t2_25", formulas.closure(2, [1] * 25))):
        lines.append("\t".join(["braid_index_lower_bound", case,
                                generator.pd_text(crossings), "-", "-",
                                "InvalidInput:pd", "-", "-"]))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {count} value rows and 2 error rows to {path.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
