"""Check the PyPI readme: its example, its links, its text and the package metadata."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

PYTHON_DIR = Path(__file__).resolve().parents[1]
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")


def test_readme_example() -> None:
    """Given the first python block, its printed output equals the next text block."""
    match = re.search(r"^```python\n(.*?)^```$", README, re.MULTILINE | re.DOTALL)
    assert match is not None
    output = re.search(r"^```text\n(.*?)^```$", README[match.end() :], re.MULTILINE | re.DOTALL)
    assert output is not None
    result = subprocess.run(  # The repository readme is the only input.
        [sys.executable, "-c", match[1]],
        capture_output=True,
        check=True,
        text=True,
        timeout=30,
    )
    assert result.stdout == output[1]
    assert result.stderr == ""


def test_readme_sections() -> None:
    """Given the readme, the title and the sections are in the required order."""
    assert README.startswith("# pyrmathknots\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "\npip install pyrmathknots\n" in README


def test_readme_links_and_text() -> None:
    """Given the readme, every link is absolute and no repository work text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\s*\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    assert links
    assert all(link.startswith("https://") for link in links)
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README


def test_project_metadata() -> None:
    """Given pyproject.toml, it names the readme file, a short description and the urls."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    assert '\nreadme = "README.md"\n' in text
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])
