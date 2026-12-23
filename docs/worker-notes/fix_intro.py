"""Replace the introduction of each language page with the plain introduction of functions.md.

Run: python3 -I fix_intro.py [--write]   (run from the repository root)
"""
import re
import sys
from pathlib import Path

WRITE = "--write" in sys.argv
SOURCE = Path("docs/pages/functions.md").read_text(encoding="utf-8")
BLOCK = SOURCE.split("## In plain words\n", 1)[1].split("\n## Words to know", 1)[0].strip("\n")
PAGES = [
    "docs/c-api.md", "docs/perl.md", "docs/ada.md", "docs/matlab.md", "docs/excel.md",
    "java/README.md", "go/README.md", "python/README.md", "wasm/js/README.md",
]


def slug(title: str) -> str:
    """GitHub heading anchor: lower case, no punctuation but - and _, spaces to hyphens."""
    text = title.replace("`", "").strip().lower()
    text = re.sub(r"[^\w\- ]", "", text)
    return text.replace(" ", "-")


def norm(name: str) -> str:
    return re.sub(r"[`()_ :]", "", name).lower()


def function_names(block: str) -> set:
    names = set(re.findall(r"\[([a-z][a-z_]*)\]\(#\1\)", block))
    names |= set(re.findall(r"`([a-z][a-z_]*)`", block))
    return names


NAMES = function_names(BLOCK)


def convert(block: str, headings: list, page: str) -> tuple:
    problems = []
    mapping = {}
    for name in sorted(NAMES):
        hits = [h for h in headings if norm(h.replace("(", "").replace(")", "")) == norm(name)]
        if not hits:
            hits = [h for h in headings if norm(h).endswith(norm(name))]
        if not hits and page == "docs/ada.md":
            # Ada has not got this function yet: the name links to the page section that lists them.
            title = "_".join(part.capitalize() for part in name.split("_"))
            block = block.replace(f"[{name}](#{name})", f"[{title}](#functions-that-ada-does-not-have-yet)")
            block = block.replace(f"`{name}`", f"`{title}`")
            continue
        if not hits:
            problems.append(f"no heading for {name}")
            continue
        mapping[name] = hits[0]
    for name, heading in mapping.items():
        title = heading.replace("`", "").replace("()", "").strip()
        block = block.replace(f"[{name}](#{name})", f"[{title}](#{slug(title)})")
        block = block.replace(f"`{name}`", f"`{title}`")
    for link in re.findall(r"\]\(([^)]*)\)", block):
        if not (link.startswith("#") or link.startswith("http")):
            problems.append(f"relative link {link}")
        elif link.startswith("#"):
            anchor = link[1:]
            if anchor not in {slug(h) for h in headings}:
                problems.append(f"anchor {anchor} has no heading")
    return block, problems


for page in PAGES:
    path = Path(page)
    text = path.read_text(encoding="utf-8")
    if "## In plain words\n" not in text:
        print(f"{page}: no 'In plain words' section")
        continue
    head, rest = text.split("## In plain words\n", 1)
    if "\n## " in rest:
        old, tail = rest.split("\n## ", 1)
        tail = "## " + tail
    else:
        old, tail = rest, ""
    headings = [h.strip() for h in re.findall(r"^#{2,6} (.+)$", text, re.MULTILINE)]
    new_block, problems = convert(BLOCK, headings, page)
    print(f"{page}: old intro {len(old.splitlines())} lines; problems: {problems}")
    if WRITE and not problems:
        path.write_text(head + "## In plain words\n" + new_block + "\n\n" + tail, encoding="utf-8")
        print(f"{page}: written")
