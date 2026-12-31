# Exact numbers use fractions; cited marks measurements; exact-ok marks limits or constant tables.
"""Check scoped Rust decimal tokens without rounding their values to binary floats."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

_NON_CODE = re.compile(
    r'//[^\n]*|/\*|\b(?:br|cr|r)\#*"|"(?:\\[\s\S]|[^"\\])*"'
    r"|'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])'"
)
_TOKEN = re.compile(
    r"0[xob][0-9a-fA-F_]+(?:[a-zA-Z][a-zA-Z0-9_]*)?"
    r"|[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:[a-zA-Z][a-zA-Z0-9_]*)?"
    r"|\.\.=?|[^\W\d]\w*|[^\s]"
)
_MARK = re.compile(r"(cited|exact-ok)(-begin|-end)?\s*:(.*)\Z")
_END = re.compile(r"(cited|exact-ok)-end\s*\Z")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    cursor = start + 2
    while depth:
        match = re.search(r"/\*|\*/", text[cursor:])
        if match is None:
            return len(text)
        cursor += match.end()
        depth += 1 if match.group() == "/*" else -1
    return cursor


def non_code_end(text: str, match: re.Match[str]) -> int:
    """Extend an opening block comment or raw string to its closing delimiter."""
    opening = match.group()
    if opening == "/*":
        return block_end(text, match.start())
    if opening.startswith(("r", "br", "cr")):
        closing = '"' + "#" * opening.count("#")
        end = text.find(closing, match.end())
        return len(text) if end < 0 else end + len(closing)
    return match.end()


def mask_non_code(text: str) -> tuple[str, list[tuple[int, str]]]:
    """Blank comments and quoted literals, preserving line and token boundaries."""
    chunks: list[str] = []
    comments: list[tuple[int, str]] = []
    cursor = 0
    while (match := _NON_CODE.search(text, cursor)) is not None:
        end = non_code_end(text, match)
        chunks.extend(
            (text[cursor : match.start()], re.sub(r"[^\n]", " ", text[match.start() : end]))
        )
        if match.group().startswith("//"):
            line = text.count("\n", 0, match.start()) + 1
            comments.append((line, match.group()[2:].strip()))
        cursor = end
    chunks.append(text[cursor:])
    return "".join(chunks), comments


def production_code(code: str) -> str:
    """Stop only at a test attribute on its own code line."""
    chunks: list[str] = []
    for line in code.splitlines(keepends=True):
        if line.strip() == "#[cfg(test)]":
            break
        chunks.append(line)
    return "".join(chunks)


def marked_lines(comments: list[tuple[int, str]], last_line: int, path: str) -> set[int]:
    """Validate mark reasons and collect lines covered by citation or exactness marks."""
    allowed: set[int] = set()
    active: dict[str, int] = {}
    for line, comment in comments:
        if line > last_line:
            break
        if end := _END.fullmatch(comment):
            start = active.pop(end[1], line)
            allowed.update(range(start, line))
        elif mark := _MARK.fullmatch(comment):
            kind, mode, reason = mark.groups()
            if not reason.strip():
                msg = f"{path}:{line}: mark {kind}{mode or ''} needs text after the colon"
                raise ValueError(msg)
            if mode == "-begin":
                active.setdefault(kind, line)
            elif mode is None:
                allowed.add(line)
    for start in active.values():
        allowed.update(range(start, last_line + 1))
    return allowed


def is_exact(literal: str) -> bool:
    """Test a decimal's reduced denominator using exact rational arithmetic."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def decimal_tokens(code: str) -> list[tuple[int, str]]:
    """Find decimal literals, excluding integer suffixes, base literals and tuple indices."""
    found: list[tuple[int, str]] = []
    previous = ""
    for match in _TOKEN.finditer(code):
        token = match.group()
        if (
            token[0].isdigit()
            and not token.startswith(("0x", "0o", "0b"))
            and previous != "."
            and not re.fullmatch(r"[0-9][0-9_]*[iu](?:8|16|32|64|128|size)", token)
            and ("." in token or "e" in token.lower() or token.endswith(("f32", "f64")))
        ):
            found.append((code.count("\n", 0, match.start()) + 1, token))
        previous = token
    return found


def check_text(text: str, path: str) -> None:
    """Reject unmarked decimals whose reduced denominators are not powers of two."""
    code, comments = mask_non_code(text)
    code = production_code(code)
    allowed = marked_lines(comments, len(code.splitlines()), path)
    for line, literal in decimal_tokens(code):
        if line not in allowed and not is_exact(literal):
            msg = f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
            raise ValueError(msg)


def passing_cases() -> tuple[str, ...]:
    """Provide every required accepted spelling and lexical context, plus edge cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        "/* 0.1 /* 0.1 */ 0.1 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\n'; '\\u{31}'; '\\x31'; b'0'; 0.5",
        'br###"0.1 // cited: hidden"###; c"0.1"',
        '"escaped \\"0.1"; 0.5',
        "/* #[cfg(test)] */\n0.5",
        "// cited-begin: first\n// exact-ok-begin: second\n// cited-end\n0.3",
        "3_i64 + 0xff_u8 + 0o7u64 + 0b1u32 + 1..=2 + 1.foo()",
        "7usize + 3isize + 2u128 + 1i8",
        '0.1; // cited: source "quoted"',
        '0.5; // an ordinary comment ends in a quote "\n0.5',
    )


def failing_cases() -> tuple[str, ...]:
    """Provide every required rejected spelling and invalid or ineffective mark."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: table\n0.3\n// exact-ok-end\n0.3",
        'r##"0.3"##; 0.1',
        "/* nested /* 0.3 */ */ 0.1",
        "fn f<'a>(x: &'a f64) { 0.1; }",
        '"#[cfg(test)]";\n0.1',
        '"// cited: fake"; 0.1',
        "0.1; /* cited: fake */",
        "0.1; // cited-begin:",
        "0.1; // exact-ok-begin:",
        "1..0.1",
        "..1e-7",
        "1..=0.1",
    )


def rejection_message(text: str) -> str:
    """Require rejection and return its diagnostic for checks outside exception handling."""
    try:
        check_text(text, "case.rs")
    except ValueError as error:
        return str(error)
    msg = f"invalid decimal or mark was accepted: {text!r}"
    raise AssertionError(msg)


def self_test() -> None:
    """Run in-memory acceptance, rejection and exact diagnostic regression cases."""
    for text in passing_cases():
        check_text(text, "case.rs")
    for text in failing_cases():
        message = rejection_message(text)
        assert re.match(r"case\.rs:[0-9]+: (literal |mark )", message), message
    message = rejection_message("fn f() {\n    0.3333333333333333;\n}")
    assert message == (
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    )
    print("check_exact_numbers self-test: ok")


def check_scope() -> None:
    """Check each listed file, with paths relative to the repository root."""
    for name in Path("tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name:
            continue
        path = Path(name)
        if not path.is_file():
            msg = f"{name}: scope path is not a file"
            raise ValueError(msg)
        check_text(path.read_text(encoding="utf-8"), name)
    print("check_exact_numbers: ok")


def main() -> int:
    """Run the scope check or its independent in-memory self-test."""
    if sys.argv[1:] not in ([], ["--self-test"]):
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        if sys.argv[1:]:
            self_test()
        else:
            check_scope()
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
