"""Check the action pins of the workflow files (standard library only, no network).

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not exist
(aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b), or when a `uses: owner/repo@<ref>` line
has a ref made only of hex characters that is not 40 lowercase hex characters.

Usage: python3 -I tools/check_action_pins.py [--self-test]
"""

import re
import sys
from pathlib import Path

WORKFLOWS = Path(".github/workflows")
BAD_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PIN = "7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)@([^\s#]+)")
HEX = re.compile(r"[0-9a-fA-F]+")
FULL_SHA = re.compile(r"[0-9a-f]{40}")


def problems(name: str, text: str) -> list[str]:
    """Return a list of 'name:line: why' strings for one workflow text."""
    found: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PIN in line:
            found.append(
                f"{name}:{number}: pins the commit {BAD_PIN}, which does not exist; "
                f"use pypa/gh-action-pypi-publish@{GOOD_PIN}"
            )
            continue
        match = USES.match(line)
        if match and HEX.fullmatch(match.group(2)) and not FULL_SHA.fullmatch(match.group(2)):
            found.append(
                f"{name}:{number}: sha {match.group(2)!r} is not 40 lowercase hex characters"
            )
    return found


def self_test() -> int:
    """Run the three self-test cases: the bad pin, a short sha, and a correct file."""
    bad = (
        "jobs:\n  publish:\n    steps:\n"
        f"      - uses: pypa/gh-action-pypi-publish@{BAD_PIN} # v1.14.3\n"
    )
    short = "jobs:\n  build:\n    steps:\n      - uses: actions/checkout@deadbee\n"
    good = (
        "jobs:\n  publish:\n    steps:\n"
        f"      - uses: pypa/gh-action-pypi-publish@{GOOD_PIN} # v1.14.3\n"
        "      - uses: actions/checkout@v4\n"
    )
    cases = [
        ("bad pin", problems("bad.yml", bad), 1),
        ("short sha", problems("short.yml", short), 1),
        ("correct file", problems("good.yml", good), 0),
    ]
    for label, found, expected in cases:
        if len(found) != expected:
            print(
                f"self-test failed: {label}: expected {expected} problem(s), got {found}",
                file=sys.stderr,
            )
            return 1
    if not problems("bad.yml", bad)[0].startswith("bad.yml:4:"):
        print("self-test failed: the bad pin must name the line", file=sys.stderr)
        return 1
    print("action pin self-test: 3 cases passed")
    return 0


def main() -> int:
    """Check every workflow file under .github/workflows; return the exit status."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    found: list[str] = []
    if WORKFLOWS.is_dir():
        for path in sorted(WORKFLOWS.iterdir()):
            if path.suffix in (".yml", ".yaml"):
                found.extend(problems(str(path), path.read_text(encoding="utf-8")))
    for line in found:
        print(f"gate: ERROR: {line}", file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
