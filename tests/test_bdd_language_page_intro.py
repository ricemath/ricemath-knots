"""Check in-page anchors in the shared language page introduction."""
import re
from pathlib import Path

PAGES = (
    "docs/c-api.md", "docs/perl.md", "docs/ada.md", "docs/matlab.md",
    "docs/excel.md", "java/README.md", "go/README.md", "python/README.md",
    "wasm/js/README.md",
)


def test_each_language_page_intro_anchor_has_a_heading() -> None:
    """Every in-page link in each introduction points to a heading."""
    for name in PAGES:
        text = Path(name).read_text(encoding="utf-8")
        intro = text.split("## In plain words\n", 1)[1].split("\n## ", 1)[0]
        headings = re.findall(r"^#{2,6} (.+)$", text, re.MULTILINE)
        anchors = {
            re.sub(r"[^a-z0-9 -]", "", title.strip("`").lower().replace("_", "-"))
            .replace(" ", "-")
            for title in headings
        } | {
            re.sub(r"[^a-z0-9 _-]", "", title.strip("`").lower()).replace(" ", "-")
            for title in headings
        }
        links = re.findall(r"\]\(#([^)]*)\)", intro)
        assert links, f"{name}: introduction has no in-page links"
        for anchor in links:
            assert anchor in anchors, f"{name}: missing heading for #{anchor}"
