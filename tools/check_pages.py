"""Check the user pages (standard library only).

functions.md must have a section and an "In plain words" paragraph for each public function of the
crate root. Each page with the user-page line must have the Languages line, the footer, release
notes, no banned text and the exact plain words of each function it documents.

Usage:
  python3 -I tools/check_pages.py              check the repository
  python3 -I tools/check_pages.py --self-test
"""

import pathlib
import re
import sys
import tempfile

B = "https://github.com/ricemath/ricemath-knots/blob/main/"
LANGS = [
    ("Rust", B + "README.md"),
    ("Go", B + "go/README.md"),
    ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"),
    ("C", B + "docs/c-api.md"),
    ("R", B + "r/README.md"),
    ("Perl", B + "docs/perl.md"),
    ("Java", B + "java/README.md"),
    ("Ada", B + "docs/ada.md"),
    ("Kotlin", B + "kotlin/README.md"),
    ("Fortran", B + "fortran/README.md"),
    ("COBOL", B + "cobol/README.md"),
    ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET", B + "csharp/README.md"),
    ("Excel", B + "docs/excel.md"),
    ("PHP", B + "php/README.md"),
    ("Swift", B + "swift/README.md"),
    ("Visual Basic", B + "vb/README.md"),
    ("Blood", B + "blood/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in LANGS)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option."
)
MARK = "<!-- user-page -->"
BANNED = [
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
    "route X", "not yet published", "names no overlap",
]
PAGES = [
    "README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "java/README.md",
    "csharp/README.md", "fortran/README.md", "cobol/README.md", "docs/*.md", "docs/pages/*.md",
    "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md", "blood/README.md",
]
PREP = "<!-- package: in preparation -->"
SPECIAL = ("docs/pages/functions.md", "docs/pages/under-construction.md")
PLAIN = re.compile(r"^\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", re.MULTILINE | re.DOTALL)


def norm(text: str) -> str:
    """Return a name without case, underscores, backticks and parentheses."""
    return text.replace("_", "").replace("`", "").replace("()", "").strip().lower()


def root_functions(root: pathlib.Path) -> list[str]:
    """Return the public function names that src/lib.rs re-exports."""
    src = (root / "src/lib.rs").read_text(encoding="utf-8")
    names: list[str] = []
    for block in re.findall(r"^pub use [^;]*;", src, re.MULTILINE):
        tail = block.split("{", 1)[1] if "{" in block else block.rsplit("::", 1)[-1]
        names += re.findall(r"\b([a-z][a-z0-9_]*)\b", tail)
    return sorted(set(names))


def sections(text: str) -> dict[str, str]:
    """Map the normalized text of each `###` header to the body below it."""
    parts = re.split(r"^### (.+)$", text, flags=re.MULTILINE)
    return {norm(parts[i]): parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def plain(body: str | None) -> str | None:
    """Return the plain-words paragraph of a section body, or None."""
    match = PLAIN.search(body or "")
    return " ".join(match.group(1).split()) if match else None


def check_functions(root: pathlib.Path, funcs: list[str]) -> tuple[list[str], dict[str, str]]:
    """Check functions.md; return the errors and the plain words of each function."""
    path = root / "docs/pages/functions.md"
    secs = sections(path.read_text(encoding="utf-8")) if path.exists() else {}
    errs: list[str] = []
    ref: dict[str, str] = {}
    for func in funcs:
        words = plain(secs.get(norm(func)))
        if norm(func) not in secs:
            errs.append(f"docs/pages/functions.md: no ### section for function {func}")
        elif not words:
            errs.append(f"docs/pages/functions.md: no 'In plain words' paragraph for {func}")
        else:
            ref[norm(func)] = words
    return errs, ref


def check_page(rel: str, text: str, ref: dict[str, str]) -> list[str]:
    """Check one page that has the user-page line."""
    errs: list[str] = []
    if LANGUAGES not in text:
        errs.append(f"{rel}: the Languages line is missing or wrong")
    if FOOTER not in text:
        errs.append(f"{rel}: the footer text is missing or wrong")
    if rel not in SPECIAL and "## Release notes" not in text:
        errs.append(f"{rel}: '## Release notes' is missing")
    cut = text.rfind("\n## Technical notes")
    body = (text[:cut] if cut >= 0 else text).lower()
    errs += [f"{rel}: banned text '{b}'" for b in BANNED if b.lower() in body]
    if rel in SPECIAL or PREP in text:
        return errs
    secs = sections(text)
    left: set[str] = set()
    for found in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        left |= {norm(x) for x in re.split(r"[,\s]+", found.group(1)) if x}
    for name, words in ref.items():
        sec = secs.get(name, secs.get("new" + name))
        if sec is None and name not in left and "new" + name not in left:
            errs.append(f"{rel}: function {name} has no section and is not left out")
        elif sec is not None and plain(sec) != words:
            errs.append(f"{rel}: the plain words of {name} differ from functions.md")
    return errs


def check(root: pathlib.Path) -> list[str]:
    """Return the faults of the pages under root."""
    errs, ref = check_functions(root, root_functions(root))
    seen: set[pathlib.Path] = set()
    for pattern in PAGES:
        for path in sorted(root.glob(pattern)):
            text = path.read_text(encoding="utf-8")
            if path not in seen and MARK in text:
                errs += check_page(path.relative_to(root).as_posix(), text, ref)
            seen.add(path)
    return errs


def self_test() -> int:
    """Run each good and bad case on a temporary tree."""
    fpage = (f"# t\n\n{LANGUAGES}\n\n### alpha_one\n\n**In plain words:** Say it.\n\n### beta\n\n"
             f"**In plain words:** Say two.\n\n{FOOTER}\n\n{MARK}\n")
    good = ("### AlphaOne\n\n**In plain words:** Say it.\n\n### beta\n\n"
            "**In plain words:** Say two.\n")
    release = "## Release notes\n\nx\n"

    def page(body: str, lang: str = LANGUAGES, foot: str = FOOTER, rel: str = release) -> str:
        return f"# R\n\n{lang}\n\n{body}\n{rel}\n{foot}\n\n{MARK}\n"

    prep = page(PREP + "\nThe X package is in preparation.\n")
    only_beta = "### beta\n\n**In plain words:** Say two.\n"
    cases = [
        ("good", fpage, page(good), True),
        ("not-in-language", fpage, page(only_beta + "\nNot in this language: alphaOne\n"), True),
        ("technical notes", fpage, page(good) + "\n## Technical notes\n\nfixture\n", True),
        ("missing section", fpage, page(only_beta), False),
        ("changed words", fpage, page(good.replace("Say it", "Say it again")), False),
        ("no footer", fpage, page(good, foot="---"), False),
        ("no languages", fpage, page(good, lang="**Languages:** x"), False),
        ("banned", fpage, page(good + "\nSee PLAN.md\n"), False),
        ("no release notes", fpage, page(good, rel=""), False),
        ("in preparation", fpage, prep, True),
        ("no in-preparation line, no functions", fpage, prep.replace(PREP, ""), False),
        ("functions.md lacks function", fpage.replace("### beta", "### other"), page(good), False),
        ("functions.md lacks words", fpage.replace("**In plain words:** Say two.", "x"),
         page(good), False),
    ]
    failed = False
    for name, funcs_md, other, want in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            lib = "pub use a::{alpha_one, beta, MAX_X, Thing};\npub use e::Error;\n"
            files = {"src/lib.rs": lib, "docs/pages/functions.md": funcs_md, "README.md": other}
            for rel, text in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(text, encoding="utf-8")
            faults = check(root)
            if bool(faults) == want:
                failed = True
                print("self-test FAIL:", name, faults)
    print("self-test", "FAILED" if failed else "ok")
    return 1 if failed else 0


def main() -> int:
    """Run the self-test or check the repository."""
    if "--self-test" in sys.argv:
        return self_test()
    errs = check(pathlib.Path(__file__).resolve().parent.parent)
    for err in errs:
        print("check_pages:", err)
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
