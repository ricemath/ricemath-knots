"""Check the rustdoc sections of every `pub fn` in src/**/*.rs (standard library only).

Each public function needs `# Usage`, `# Examples` and `# See also` in its `///` block, and
`# Errors` when its return type names `Result`. Prints `file:line` and the missing sections.
Exit 1 when a section is missing or no function is found. Optional argument: the crate root.
"""

import re
import sys
from pathlib import Path

PUB_FN = re.compile(r'pub\s+(?:(?:const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*fn\s+(?:r#)?(\w+)')
STRING = re.compile(r'"(?:\\.|[^"\\])*"')
SECTIONS = ("Usage", "Examples", "See also")
OPEN, CLOSE = "([{", ")]}"


def skip_attributes(line: str, depth: int) -> tuple[str, int]:
    """Drop the attributes at the start of a line; return the rest and the open bracket depth."""
    while depth or line.startswith(("#[", "#![")):
        bare = STRING.sub('""', line)
        for pos, char in enumerate(bare):
            depth += (char in OPEN) - (char in CLOSE)
            if depth == 0 and char in CLOSE:
                line = bare[pos + 1 :].strip()
                break
        else:
            return "", depth
    return line, 0


def returns_result(lines: list[str]) -> bool:
    """Tell whether the signature starting at `lines[0]` returns a type that names `Result`."""
    depth = 0
    returned: list[str] | None = None
    for raw in lines:
        code = STRING.sub('""', raw).split("//")[0]
        for part in re.findall(r"->|\w+|\S", code):
            if depth == 0 and part in ("{", ";", "where"):
                return "Result" in (returned or [])
            if depth == 0 and part == "->":
                returned = []
                continue
            depth += (part in OPEN) - (part in CLOSE)
            if returned is not None:
                returned.append(part)
    return "Result" in (returned or [])


def headings(doc: list[str]) -> set[str]:
    """Return the level-one headings of a doc block, ignoring the lines of code fences."""
    found = set()
    fenced = False
    for line in (d.strip() for d in doc):
        if line.startswith(("```", "~~~")):
            fenced = not fenced
        elif not fenced and line.startswith("# "):
            found.add(line[2:].strip())
    return found


def check_file(path: Path, name: str) -> tuple[int, list[str]]:
    """Check one source file; return the number of public functions and the messages."""
    lines = path.read_text(encoding="utf-8").splitlines()
    count = 0
    messages = []
    doc: list[str] = []
    depth = 0
    for number, raw in enumerate(lines, 1):
        line = raw.strip()
        if not depth and line.startswith("///") and not line.startswith("////"):
            doc.append(line[3:])
            continue
        if not depth and (not line or line.startswith("//")):
            continue
        line, depth = skip_attributes(line, depth)
        if not line or line.startswith("//"):
            continue
        match = PUB_FN.match(line)
        if match:
            count += 1
            wanted: list[str] = list(SECTIONS)
            if returns_result([line, *lines[number:]]):
                wanted.append("Errors")
            have = headings(doc)
            missing = [f"# {s}" for s in wanted if s not in have]
            if missing:
                messages.append(f"{name}:{number}: pub fn {match[1]} lacks {', '.join(missing)}")
        doc = []
    return count, messages


def main() -> int:
    """Run the check; return the exit code."""
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2]
    total = 0
    errors: list[str] = []
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated number forms inherit documentation from their plain functions.
        if path.is_relative_to(root / "src/generated"):
            continue
        count, messages = check_file(path, path.relative_to(root).as_posix())
        total += count
        errors += messages
    if not total:
        errors.append(f"{root}/src: no pub fn found")
    for e in errors:
        print(f"check_fn_docs: {e}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_fn_docs: {total} public functions, all sections present")
    return 0


if __name__ == "__main__":
    sys.exit(main())
