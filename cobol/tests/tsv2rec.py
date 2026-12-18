"""Turn the rows of tests/fixtures/exact.tsv into fixed-width records for cobol/tests/replay.cob.

Usage: python3 -I cobol/tests/tsv2rec.py tests/fixtures/exact.tsv records.txt

A record has the function name in 24 characters, then numbers of 20 characters each (a sign
and 19 digits): the error kind (0 value, 1 invalid input, 2 no value); the PD code as the
crossing count and the labels; two braids as strands, length and letters; the integer
arguments as a count and the values; the expected result as a count and the values.
The record "skip" stands for a row that holds a number which the COBOL types cannot take
(a label outside 0 to 255, a letter outside -128 to 127, a negative size). The program
counts skipped rows and prints the count.
"""

import sys
from pathlib import Path

NAME_WIDTH = 24
MAX_TOKENS = 3300
MAX_EXPECTED = 2100


def ints(text: str, sep: str) -> list[int]:
    """Split text at sep into integers. '-' or empty gives none."""
    if text in ("-", ""):
        return []
    return [int(part) for part in text.split(sep)]


def pd_tokens(text: str) -> list[int] | None:
    """Return the crossing count, then four labels per crossing (at most 64 crossings)."""
    crossings = [ints(c, ",") for c in text.split(";")] if text != "-" else []
    if any(len(c) != 4 or any(not 0 <= v <= 255 for v in c) for c in crossings):
        return None
    out = [len(crossings)]
    for crossing in crossings[:64]:
        out.extend(crossing)
    return out


def braid_tokens(text: str) -> list[int] | None:
    """Strands, length, then the letters (at most 64)."""
    if text == "-":
        return [0, 0]
    head, _, tail = text.partition(":")
    letters = ints(tail, ",")
    strands = int(head)
    if not 0 <= strands < 2**32 or any(not -128 <= v <= 127 for v in letters):
        return None
    return [strands, len(letters), *letters[:64]]


def record(row: list[str]) -> str:
    """One record for a row, or the skip record."""
    name, _case, pd, braid, args, err, expected = row[:7]
    kind = 0 if err == "-" else (2 if err.startswith("NoVal") else 1)
    first, _, second = braid.partition("|")
    parts = [pd_tokens(pd), braid_tokens(first), braid_tokens(second or "-")]
    values = ints(args, ";")
    if any(p is None for p in parts) or any(not 0 <= v < 2**32 for v in values):
        return "skip"
    results = ints(expected, ";") if kind == 0 else []
    if len(results) > MAX_EXPECTED:
        return "skip"
    tokens = [kind, *parts[0], *parts[1], *parts[2], len(values), *values, len(results), *results]
    if len(tokens) > MAX_TOKENS:
        return "skip"
    return name.ljust(NAME_WIDTH) + "".join(f"{v:+020d}" for v in tokens)


def main(argv: list[str]) -> None:
    """Read the fixture file argv[1] and write the records to argv[2]."""
    if len(argv) != 3:
        sys.exit(__doc__)
    count = 0
    with (
        Path(argv[1]).open(encoding="utf-8") as src,
        Path(argv[2]).open("w", encoding="utf-8") as dst,
    ):
        for raw in src:
            line = raw.rstrip("\n")
            if not line or line.startswith(("#", "function\t")):
                continue
            row = line.split("\t")
            if len(row) < 7:
                continue
            dst.write(record(row) + "\n")
            count += 1
    print(f"tsv2rec: {count} records")


main(sys.argv)
