"""Check the runnable Python example and the public API documentation."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_knots as k

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Extract the nonempty text block after the exact example marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    match = re.match(r"\s*```text\n([^`]+)```", document.split(marker)[1])
    assert match is not None
    block = match[1]
    assert block.strip()
    return block


def test_example_output() -> None:
    """Given the example, its output equals both documented example blocks."""
    example = "python/examples/example.py"
    document = (ROOT / "docs/python.md").read_text()
    expected = output_block(document, example)
    c_document = (ROOT / "docs/c-api.md").read_text()
    assert expected == output_block(c_document, "capi/examples/example.c")
    result = subprocess.run(  # The fixed repository example has no external input.
        args=[sys.executable, str(ROOT / example)],
        cwd=ROOT,
        capture_output=True,
        check=True,
        text=True,
        timeout=10,
    )
    assert result.stdout == expected
    assert result.stderr == ""


def test_document_api() -> None:
    """Given the Python guide, required sections and every public API name are present."""
    document = (ROOT / "docs/python.md").read_text()
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    table_names = set(re.findall(r"^\| `([a-zA-Z_]+)(?:\([^`]*\))?` \|", document, re.MULTILINE))
    assert set(k.__all__) <= table_names
