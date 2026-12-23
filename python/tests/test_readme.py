"""Check the PyPI readme: its examples, its links, its section order and the package metadata."""

import re
import runpy
import tomllib
from pathlib import Path

import pyrmathknots
import pytest

PYTHON_DIR = Path(__file__).resolve().parents[1]
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
BLOCKS = re.compile(
    r"^```python\n((?:(?!```).*\n)*)```\n\n[^\n`]*\n\n```text\n((?:(?!```).*\n)*)```$", re.MULTILINE
)
FUNCTIONS = [n for n in pyrmathknots.__all__ if n[0].islower()]
FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")


def test_readme_examples(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    """Given each python block, its printed output equals the text block after it."""
    found = BLOCKS.findall(README)
    assert len(found) >= len(FUNCTIONS) + 3
    for number, (code, expected) in enumerate(found):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        runpy.run_path(str(script))
        result = capsys.readouterr()
        assert result.out == expected, code
        assert result.err == ""


def test_readme_sections() -> None:
    """Given the readme, the title and the sections are in the required order."""
    assert README.startswith("# pyrmathknots\n\n**Languages:**")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "In plain words",
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "\npip install pyrmathknots\n" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_each_function_has_a_section() -> None:
    """Given the public functions, each has its own section with every field."""
    assert len(FUNCTIONS) == 31
    for name in FUNCTIONS:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^### |^## )", README, re.MULTILINE | re.DOTALL)
        assert match is not None, name
        body = match[1]
        for field in FIELDS:
            assert f"**{field}:**" in body, (name, field)
        assert f"(#{name})" in README


def test_readme_links_and_text() -> None:
    """Given the readme, every link is absolute or in the page, and no work text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\s*\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    assert links
    assert all(link.startswith(("https://", "#")) for link in links)
    anchors = set(re.findall(r"^### `(\w+)`$", README, re.MULTILINE))
    assert all(link[1:] in anchors for link in links if link.startswith("#"))
    for text in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3", "PLAN.md"):
        assert text not in README
    assert "justanyone.com" in README


def test_project_metadata() -> None:
    """Given pyproject.toml, it names the readme, a short description, keywords and the urls."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    assert '\nreadme = "README.md"\n' in text
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert len(project["keywords"]) >= 5
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    urls = project["urls"]
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= set(urls)
    assert urls["Repository"] == "https://github.com/ricemath/ricemath-knots"
