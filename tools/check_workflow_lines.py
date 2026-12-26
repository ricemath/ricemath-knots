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


def check_text(path: str, text: str) -> list[str]:
    """Return a list of error strings for a workflow file."""
    errors: list[str] = []
    in_block = False
    block_indent = 0

    step_indent: int | None = None
    step_has_uses = False
    step_bad_line: int | None = None
    step_bad_key: str | None = None

    def flush_step() -> None:
        nonlocal step_indent, step_has_uses, step_bad_line, step_bad_key
        if step_has_uses and step_bad_line is not None and step_bad_key is not None:
            errors.append(
                f"{path}:{step_bad_line}: step with uses: also has {step_bad_key}:"
            )
        step_indent = None
        step_has_uses = False
        step_bad_line = None
        step_bad_key = None

    for lineno, raw in enumerate(text.splitlines(), 1):
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue

        indent = len(raw) - len(raw.lstrip(" "))
        if in_block:
            if indent > block_indent:
                continue
            in_block = False

        m = KEY_VALUE_RE.match(raw)
        if not m:
            continue

        dash = m.group(2)
        key = m.group(3)
        val = (m.group(4) or "").rstrip()

        if dash is not None:
            if step_indent is None or indent <= step_indent:
                flush_step()
                step_indent = indent
        elif step_indent is not None and indent <= step_indent:
            flush_step()

        if key in ("run", "name") and val:
            if val[0] in ("|", ">"):
                in_block = True
                block_indent = indent
            elif val[0] not in ("'", '"'):
                if ": " in val or val.endswith(":"):
                    errors.append(
                        f"{path}:{lineno}: unquoted {key}: value has ': ' or ends with ':'"
                    )

        if step_indent is not None:
            if key == "uses":
                step_has_uses = True
            elif key in ("shell", "run") and step_bad_line is None:
                step_bad_line = lineno
                step_bad_key = key

    flush_step()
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
    assert check_text("good.yml", good) == []
    return 0


def main(argv: list[str]) -> int:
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
