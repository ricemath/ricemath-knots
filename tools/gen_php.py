"""Make php/src/declarations.h, the C declarations for FFI::cdef, from the C header.

Usage:
  python3 -I tools/gen_php.py           write php/src/declarations.h
  python3 -I tools/gen_php.py --check   fail when the file is not up to date
"""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi/include/ricemath_knots.h"
OUTPUT = ROOT / "php/src/declarations.h"
COMMENT = re.compile(r"/\*.*?\*/", re.DOTALL)
TYPEDEF = re.compile(r"typedef struct \{.*?\} (\w+);", re.DOTALL)
PROTOTYPE = re.compile(r"^[A-Za-z_][^;{}#]*\brm_knots_\w+\([^;]*\);", re.MULTILINE)


def declarations(text: str) -> str:
    """Return the typedefs and the prototypes of the header, each one time."""
    body = COMMENT.sub("", text)
    seen: set[str] = set()
    parts: list[str] = []
    for match in TYPEDEF.finditer(body):
        if match.group(1) not in seen:
            seen.add(match.group(1))
            parts.append(match.group(0))
    for match in PROTOTYPE.finditer(body):
        line = " ".join(match.group(0).split())
        if line not in seen:
            seen.add(line)
            parts.append(line)
    return "\n".join(parts) + "\n"


def main() -> int:
    """Write the file, or with --check compare it."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="do not write, compare")
    args = parser.parse_args()
    text = declarations(HEADER.read_text(encoding="utf-8"))
    if not re.search(r"\brm_knots_\w+\(", text):
        message = "gen_php: the header has no function"
        sys.stderr.write(message + "\n")
        return 1
    if args.check:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.exists() else ""
        if current != text:
            message = "gen_php: php/src/declarations.h is not up to date; run tools/gen_php.py"
            sys.stderr.write(message + "\n")
            return 1
        return 0
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
