#!/usr/bin/env python3
"""Check GitHub Actions workflow YAML files for common line-level faults.

Standard-library only. Checks each .yml file for:
(a) a one-line `run:` or `name:` value that does not start with a quote, `|` or `>`
    and holds a colon and a space (`: `) or ends with a colon (`:`);
(b) a step that has `uses:` also has `shell:` or `run:`.
"""

from __future__ import annotations

import pathlib
import re
import sys

KEY_VALUE_RE = re.compile(r"^(\s*)(-\s+)?([A-Za-z0-9_-]+):(?:\s+(.*))?$")


class _StepState:
    """Track whether the current YAML list step has `uses:` and `shell:`/`run:`."""

    def __init__(self, path: str) -> None:
        self.path = path
        self.indent: int | None = None
        self.has_uses = False
        self.bad_line: int | None = None
        self.bad_key: str | None = None

    def flush(self, errors: list[str]) -> None:
        if self.has_uses and self.bad_line is not None and self.bad_key is not None:
            errors.append(
                f"{self.path}:{self.bad_line}: step with uses: also has {self.bad_key}:"
            )
        self.indent = None
        self.has_uses = False
        self.bad_line = None
        self.bad_key = None

    def advance(self, indent: int, dash: str | None, errors: list[str]) -> None:
        if dash is not None:
            if self.indent is None or indent <= self.indent:
                self.flush(errors)
                self.indent = indent
        elif self.indent is not None and indent <= self.indent:
            self.flush(errors)

    def record_key(self, key: str, lineno: int) -> None:
        if self.indent is None:
            return
        if key == "uses":
            self.has_uses = True
        elif key in ("shell", "run") and self.bad_line is None:
            self.bad_line = lineno
            self.bad_key = key


def _check_value(path: str, lineno: int, key: str, val: str, errors: list[str]) -> bool:
    """Check a `run:` or `name:` value; return True if it starts a block scalar."""
    if key not in ("run", "name") or not val:
        return False
    if val[0] in ("|", ">"):
        return True
    if val[0] not in ("'", '"') and (": " in val or val.endswith(":")):
        errors.append(
            f"{path}:{lineno}: unquoted {key}: value has ': ' or ends with ':'"
        )
    return False


def check_text(path: str, text: str) -> list[str]:
    """Return a list of error strings for a workflow file."""
    errors: list[str] = []
    in_block = False
    block_indent = 0
    step = _StepState(path)

    for lineno, raw in enumerate(text.splitlines(), 1):
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue

        indent = len(raw) - len(raw.lstrip(" "))
        if in_block and indent > block_indent:
            continue
        in_block = False

        m = KEY_VALUE_RE.match(raw)
        if not m:
            continue

        key = m.group(3)
        val = (m.group(4) or "").rstrip()
        step.advance(indent, m.group(2), errors)

        if _check_value(path, lineno, key, val, errors):
            in_block = True
            block_indent = indent

        step.record_key(key, lineno)

    step.flush(errors)
    return errors


def check_path(target: pathlib.Path) -> list[str]:
    """Check a .yml file or all .yml files in a directory."""
    files = sorted(target.glob("*.yml")) if target.is_dir() else [target]
    errors: list[str] = []
    for f in files:
        errors.extend(check_text(str(f), f.read_text(encoding="utf-8")))
    return errors


def self_test() -> int:
    """Verify the checker catches both faults and accepts valid blocks."""
    bad_run = (
        "jobs:\n"
        "  build:\n"
        "    steps:\n"
        "      - name: Write\n"
        '        run: echo "a: b"\n'
    )
    assert any("unquoted run:" in e for e in check_text("bad_run.yml", bad_run)), bad_run

    bad_uses = (
        "jobs:\n"
        "  build:\n"
        "    steps:\n"
        "      - uses: actions/checkout@1234\n"
        "        run: echo hi\n"
    )
    assert any("uses: also has run:" in e for e in check_text("bad_uses.yml", bad_uses)), bad_uses

    good = (
        "jobs:\n"
        "  build:\n"
        "    steps:\n"
        "      - name: Write\n"
        "        run: |\n"
        '          echo "a: b"\n'
        "      - uses: actions/checkout@1234\n"
    )
    assert not check_text("good.yml", good)
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the workflow files named by the one argument."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_workflow_lines.py [--self-test | <path>]", file=sys.stderr)
        return 2
    errors = check_path(pathlib.Path(argv[0]))
    for err in errors:
        print(err, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
