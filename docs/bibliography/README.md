# Source and method register

Every public function shows where its method comes from and how it works inside. A gap stays
visible until it is closed. `python3 -I tools/bibliography.py --check` (a step of `tools/gate.sh`) tests
the register; `--write` makes the generated files. The website reads these files.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the publication data
  were checked and the date, or `"no"`. Checked data do not prove that anybody read the work.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. `["Type::*"]`
  covers the plain accessors of a type that have no entry of their own. Keys: `kind`, `method` =
  `docs/methods/<module>.md#<heading>`, `refs` (a list of `{work, locator, read, via, role}`), `note`
  (and `of` for same-as).
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. A work that
    nobody read has `read = "none"` and `locator = "missing"`.
  - `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published (a correlation or standard), textbook, derived (this repository derives it),
    definition (a definition or simple helper), algorithm, constants or same-as (a bulk, `_u`, `_into` or
    typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps that the code does, the valid range and the errors, and the
  derivation or the source. A `definition` section holds a line that starts with `**Definition.**`; a
  `derived` section holds a line that starts with `**Derivation.**`.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `docs/bibliography/first-gaps.txt`: the names at the start. A name may leave the gap list, not join it.

## When a function is complete

A function is complete when it is definition or derived with the definition or a full derivation from
stated starting equations in its section; or another kind with one ref that has a locator and `read`
direct or via; or same-as a complete function. A fitted coefficient cannot be derived.

## Generated files (do not edit by hand)

`works.bib`, `docs/pages/bibliography.md`, the `# References` part of each function's rustdoc in
`src/`, the **Sources** line of each function in `docs/pages/functions.md` and the line between the
`bibliography` marks in `README.md`.

## Rules

Write what the code does; never invent a reference, page or equation. A paper gives the formula, not the
right to copy its text, tables or figures. Write "the formula is published in ...". A spec citation of a
publication has `work: <key>`, and its `read` may not say more than this register.
