# Exact numbers use fractions; cited marks measured values, exact-ok marks limits or constant tables.
"""Check scoped Rust decimal tokens without rounding their values to binary floats."""

from __future__ import annotations

import sys


def check_text(text: str, path: str) -> None:
    """Reject an unmarked decimal whose reduced denominator is not a power of two."""


def self_test() -> None:
    """Prove that a rounded fraction reports its spelling and source location."""
    try:
        check_text("fn f() {\n    0.3333333333333333;\n}", "case.rs")
    except ValueError as error:
        assert str(error) == (
            "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
        )
    else:
        msg = "rounded fraction was accepted"
        raise AssertionError(msg)
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
