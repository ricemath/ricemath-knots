# Assistant discovery

`functions.json` describes the 31 functions exported in `pyrmathknots.__all__`.
Classes and implementation helpers are not separate entries. This library has no
`_f32`, `_u`, `_propagate`, `_batch` or `_exact` forms, so each forms list is empty.
The groups follow the function page: diagrams, braids, polynomial invariants and
colourings. All labels, counts, coefficients and polynomial variables are
pure numbers (`unit: "1"`), as stated in the README input and result sections.
`whole_task` means one call answers the described question; a bracket is marked
false because it is an intermediate step toward the Jones invariant.

Sources identify existing work keys in `docs/bibliography/works.toml`, or
`definition` or `derivation` when the function register uses that category.
`remove_kinks` identifies its function-register key because that algorithm has
no registered outside work. A source key does not claim the source was read:
see the register and function page for the existing citation gaps. README.md
has no function notice requiring a `notice` field.

Inputs and result conventions come from README.md, docs/pages/functions.md,
spec/ and docs/bibliography/. Alternate names include the `KNOTS` spreadsheet
function spellings. Examples use the documented trefoil drawing, the two-strand
braid closures and the braid relation. No knot table data is used. Results are
written by the checker rather than entered by hand. For `burau_matrix`, the
return value is the count written, and `out` is the mutable matrix buffer.
Record results use their fields; `remove_kinks` returns a pair, and the ordering
is encoded as -1, 0 or 1. HOMFLY-PT keeps the full fixed coefficient grid.

Regenerate examples and the package copy with the compiled C library available:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathknots --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathknots --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathknots
```

The checked-in JSON uses one entry per line to keep the two copies within the
task's line budget. `--write` uses the supplied checker's expanded JSON format;
whitespace does not change the data or any check. Keep both copies identical.
`questions.tsv` has no header; each row is a plain-language question and its
expected function. Improve the descriptions if search misses the first three.

`node tests/assistant.mjs` runs rejection checks, examples and search, and reads
the resource through `importlib.resources.files` in both the source package and
`target/wheel-venv/bin/python`. The gate builds and installs that wheel first,
then runs tools/gate.d/30-assistant.sh with the Python library environment.
