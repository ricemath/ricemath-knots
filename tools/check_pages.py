#!/usr/bin/env python3
"""Check the user pages: functions.md is complete, and each page with the user-page line is sound.

Standard library only. Run `check_pages.py` for the repository, `check_pages.py --self-test` for the self-test.
"""
import glob
import os
import re
import sys
import tempfile

B = "https://github.com/ricemath/ricemath-knots/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANGS = [("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
         ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
         ("R (under construction)", U + "r"), ("Perl", "docs/perl.md"),
         ("Java (under construction)", U + "java"), ("Ada (under construction)", U + "ada"),
         ("Kotlin (under construction)", U + "kotlin"), ("Fortran (under construction)", U + "fortran"),
         ("MATLAB and Octave", "docs/matlab.md"), ("C# and .NET (under construction)", U + "csharp"),
         ("Excel", "docs/excel.md"), ("PHP (under construction)", U + "php"),
         ("Swift (under construction)", U + "swift"), ("Visual Basic (under construction)", U + "vb")]
LANGUAGES = "**Languages:** " + " | ".join(
    "[%s](%s)" % (n, u if u.startswith("http") else B + u) for n, u in LANGS)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.")
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "docs/*.md", "docs/pages/*.md"]
PW = re.compile(r"^\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", re.M | re.S)


def norm(s):
    return s.replace("_", "").replace("`", "").replace("()", "").strip().lower()


def root_functions(root):
    src = open(os.path.join(root, "src/lib.rs"), encoding="utf-8").read()
    names = []
    for block in re.findall(r"^pub use [^;]*;", src, re.M):
        names += [n for n in re.findall(r"\b([a-z][a-z0-9_]*)\b", block.split("{", 1)[-1])
                  if n not in ("pub", "use", "crate")]
    return sorted(set(names))


def sections(text):
    """Map normalized header text to its section body, for `###` headers."""
    parts = re.split(r"^### (.+)$", text, flags=re.M)
    return {norm(parts[i]): parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def plain(body):
    m = PW.search(body)
    return " ".join(m.group(1).split()) if m else None


def find(secs, name):
    for k in (name, "new" + name):
        if k in secs:
            return secs[k]
    return None


def check(root):
    errs = []
    fpath = os.path.join(root, "docs/pages/functions.md")
    funcs = root_functions(root)
    ftext = open(fpath, encoding="utf-8").read() if os.path.exists(fpath) else ""
    fsecs = sections(ftext)
    ref = {}
    for f in funcs:
        body = fsecs.get(norm(f))
        p = plain(body) if body is not None else None
        if body is None:
            errs.append("docs/pages/functions.md: no ### section for function %s" % f)
        elif not p:
            errs.append("docs/pages/functions.md: no 'In plain words' paragraph for %s" % f)
        else:
            ref[norm(f)] = p
    seen = set()
    for pat in PAGES:
        for path in sorted(glob.glob(os.path.join(root, pat))):
            rel = os.path.relpath(path, root)
            if rel in seen:
                continue
            seen.add(rel)
            text = open(path, encoding="utf-8").read()
            if MARK not in text:
                continue
            special = rel in ("docs/pages/functions.md", "docs/pages/under-construction.md")
            if LANGUAGES not in text:
                errs.append("%s: the Languages line is missing or wrong" % rel)
            if FOOTER not in text:
                errs.append("%s: the footer text is missing or wrong" % rel)
            if not special and "## Release notes" not in text:
                errs.append("%s: '## Release notes' is missing" % rel)
            body = text
            i = text.rfind("\n## Technical notes")
            if i >= 0:
                body = text[:i]
            low = body.lower()
            for b in BANNED:
                if b.lower() in low:
                    errs.append("%s: banned text '%s'" % (rel, b))
            if rel == "docs/pages/under-construction.md":
                continue
            secs = sections(text)
            left = set()
            for m in re.finditer(r"^Not in this language:(.*)$", text, re.M):
                left |= {norm(x) for x in re.split(r"[,\s]+", m.group(1)) if x}
            for f in funcs:
                n = norm(f)
                sec = find(secs, n) if rel != "docs/pages/functions.md" else None
                if rel == "docs/pages/functions.md":
                    continue
                if sec is None:
                    if n not in left and "new" + n not in left:
                        errs.append("%s: function %s has no section and is not in 'Not in this language'" % (rel, f))
                elif n in ref and plain(sec) != ref[n]:
                    errs.append("%s: the plain words of %s differ from functions.md" % (rel, f))
    return errs


def self_test():
    ok = True
    page_f = "# t\n\n" + LANGUAGES + "\n\n### alpha_one\n\n**In plain words:** Say it.\n\n### beta\n\n**In plain words:** Say two.\n\n" + FOOTER + "\n\n" + MARK + "\n"

    def mk(d, fpage, other):
        for p, t in (("src/lib.rs", "pub use a::{alpha_one, beta, MAX_X, Thing};\n"),
                     ("docs/pages/functions.md", fpage), ("README.md", other)):
            os.makedirs(os.path.dirname(os.path.join(d, p)), exist_ok=True)
            open(os.path.join(d, p), "w", encoding="utf-8").write(t)

    def page(body, lang=LANGUAGES, foot=FOOTER, rel="## Release notes\n\nx\n"):
        return "# R\n\n%s\n\n%s\n%s\n%s\n\n%s\n" % (lang, body, rel, foot, MARK)

    good = "### AlphaOne\n\n**In plain words:** Say it.\n\n### beta\n\n**In plain words:** Say two.\n"
    cases = [
        ("good", page_f, page(good), True),
        ("not-in-language", page_f, page("### beta\n\n**In plain words:** Say two.\n\nNot in this language: alphaOne\n"), True),
        ("technical notes", page_f, page(good) + "\n## Technical notes\n\nfixture\n", True),
        ("missing section", page_f, page("### beta\n\n**In plain words:** Say two.\n"), False),
        ("changed words", page_f, page(good.replace("Say it", "Say it again")), False),
        ("no footer", page_f, page(good, foot="---"), False),
        ("no languages", page_f, page(good, lang="**Languages:** x"), False),
        ("banned", page_f, page(good + "\nSee PLAN.md\n"), False),
        ("no release notes", page_f, page(good, rel=""), False),
        ("functions.md lacks function", page_f.replace("### beta", "### other"), page(good), False),
        ("functions.md lacks words", page_f.replace("**In plain words:** Say two.", "Say two."), page(good), False),
    ]
    for name, fp, other, want in cases:
        with tempfile.TemporaryDirectory() as d:
            mk(d, fp, other)
            got = not check(d)
            if got != want:
                ok = False
                print("self-test FAIL:", name, check(d))
    print("self-test", "ok" if ok else "FAILED")
    return 0 if ok else 1


def main():
    if "--self-test" in sys.argv:
        return self_test()
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    errs = check(root)
    for e in errs:
        print("check_pages:", e)
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
