"""Check the public names of src/ against the Blood package (standard library only).

Each public function of src/ must be a public function of blood/knots/, a function with a line
`// Not ported: NAME: reason` in blood/knots/, or a name on the line `Not in this language:` of
blood/README.md (a name with an ending that the page names is left out too).

Usage: python3 -I tools/check_blood_names.py [ROOT]
"""

import pathlib
import re
import sys

ENDINGS = ("_ratio", "_i64", "_u", "_propagate")
RUST_FN = r"^\s*pub (?:const )?(?:unsafe )?fn ([a-z][a-z0-9_]*)"
BLOOD_FN = r"^pub fn (?:[A-Za-z0-9_]+\.)?([a-z][a-z0-9_]*)\("
NOT_LISTED = "has a `Not ported` line but is not on the line `Not in this language:`"
NOT_LEFT = "a public function of src/ that is not in blood/knots/ and not left out"


def rust_names(root: pathlib.Path) -> set[str]:
    """Return the names of the public functions of src/*.rs (not pub(crate))."""
    names: set[str] = set()
    for path in sorted((root / "src").rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        names |= set(re.findall(RUST_FN, text, re.MULTILINE))
    return names


def blood_names(root: pathlib.Path) -> tuple[set[str], set[str]]:
    """Return the public names of blood/knots/ and the names of its `Not ported` lines."""
    have: set[str] = set()
    left: set[str] = set()
    for path in sorted((root / "blood/knots").glob("*.blood")):
        text = path.read_text(encoding="utf-8")
        if not path.name.endswith("_tests.blood"):
            have |= set(re.findall(BLOOD_FN, text, re.MULTILINE))
        left |= set(re.findall(r"^// Not ported: ([a-z][a-z0-9_]*):", text, re.MULTILINE))
    return have, left


def check(root: pathlib.Path) -> list[str]:
    """Return one error text for each public name that is in neither place."""
    page = (root / "blood/README.md").read_text(encoding="utf-8")
    named: set[str] = set()
    for found in re.finditer(r"^Not in this language:(.*)$", page, re.MULTILINE):
        named |= set(re.findall(r"[a-z][a-z0-9_]*", found.group(1)))
    have, left = blood_names(root)
    errs = []
    for name in sorted(rust_names(root)):
        if name in have or name in named:
            continue
        if name in left:
            errs.append(f"{name}: {NOT_LISTED}")
        elif not name.endswith(ENDINGS):
            errs.append(f"{name}: {NOT_LEFT}")
    errs.extend(f"{name}: {NOT_LISTED}" for name in sorted(left - named))
    return errs


def main() -> int:
    """Run the check on ROOT (default: the current folder)."""
    root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    errs = check(root)
    for err in errs:
        print(f"blood names: {err}", file=sys.stderr)
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
