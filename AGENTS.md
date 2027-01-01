# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points C1 to C9, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: sympy as a value source for the oracle; no text
   source was read for the formulas). To add a source: check its licence, then add a row to
   `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL, SnapPy and any other GPL or LGPL code. Owner decision of 2026-12-25. Use only public
   academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0.
   Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with
   a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was
   read; a number from memory is not a source. A free paper gives us the formula, not the right to copy
   its text, tables or figures. A function whose only named source is a paid standard stays in the gap
   list (`docs/missing-citations.txt`) with the reason "only a paid standard; closed by the owner's
   decision of 2026-12-25", and a comment with the same words stands beside its code. Write "the formula
   is published in ...", never that a paper makes a work public domain.
3. No upstream code is ported. Write the Rust code new from the mathematics in the spec and the stub doc.
   A row does not write SnapPy, KnotTheory, Regina, pyknotid or any other knot program from memory.
   sympy was called for route S and X values only.
4. No dependency and no dev-dependency (every result is an exact integer, so not even `libm`), except
   the library may depend on the shared number crate (alias `num_core`), the checked copy in
   `vendor/generated/num-core/`. No other ricemath crate without the owner's approval.
5. Knot tables (KnotInfo, Knot Atlas and others) have their own licences, not checked: ship no table
   data and type no table value. Every value comes from a diagram given by the caller or made in the
   generator.
6. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py`. Never type a fixture value. All results are exact, in `exact.tsv`
   (equality).
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   tolerance cannot be met with a correct method, report it in the commit message as `PLAN.md` ("Fixture
   rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O and route S (Python integers and
   fractions, sympy) and route X (sympy) share no code with the crate. Route P is defined in the
   generator and in the test files.
5. The fixture header names the generator, its version, the Python and sympy versions and the date.
   The rules are in the header and in the helper docs of `tests/common/`, not in a function test.
6. The generator needs sympy. The gate does not run it and needs no Python package.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It adds nothing to
   `src/lib.rs`, `src/error.rs`, `src/pd.rs`, `src/braid.rs`, `src/poly.rs`, the seed modules
   (`diagram`, `braids`), `tests/common/`, `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`. It may
   call the public API (`PdCode` and its methods, `Roles`, `BraidWord`, `LaurentPoly`, `Poly2`), the
   crate-internal helpers `crate::error::{invalid, no_value, overflow}` and the seed functions.
2. The stub module doc gives the signatures and the method to write. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `#[allow]` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Indexing is denied
   in `src/` (`clippy::indexing_slicing`): use `get`, `get_mut` or iterators. A local array above
   16384 bytes fails `clippy::large_stack_arrays`: split it. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary and the WebAssembly boundary, each time with a `// SAFETY:` comment; `src/lib.rs` keeps `#![forbid(unsafe_code)]`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use `core` only. Test files in `tests/`
   may use `std`.
9. A test file starts with a `//!` line and includes the helpers with `#[cfg(test)] mod common;`.

## 4. Lint rule (lint standard v1)

1. This crate follows lint standard v1 (`tools/lint/`, the `[workspace.lints.*]` tables of `Cargo.toml`,
   `.cargo/config.toml`). New code passes it, and no row weakens `tools/lint/` or the lint tables.
2. An exception is `#[expect(<lint>, reason = "...")]` on the smallest item, never `#[allow]`; each one
   adds its count to `tools/lint/baseline.txt` in the same change. The baseline only shrinks.
   `tools/lint/check_lints.py` (in the gate) checks this.
3. Tests compare exact values with `==` (the crate has no float).

## 5. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A missing
   locator is written `missing`. In the seed every citation is `read: none`: the books of Lickorish,
   Rolfsen, Birman and Dehornoy et al., and the papers of Alexander, Jones, Kauffman, Conway, the
   HOMFLY-PT authors, Burau, Artin, Fox, Seifert and Dehornoy were not read (they were not on the
   machine of the seed session).

3. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method
   section in `docs/methods/`, or with a line in `docs/missing-citations.txt`. `tools/bibliography.py
   --check` (in the gate) fails otherwise; `--write` makes the generated files. The form is in
   `docs/bibliography/README.md`. `docs/bibliography/first-gaps.txt` only gets shorter.

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with the lint tables of `Cargo.toml` as errors, standard names
   and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All results use
   checked integer arithmetic: an overflow is `Error::NoValue`, never a wrong value.
3. Every public function has a spec in `spec/` with the routes O, X and P, tested through
   `tests/common/` and the test file of the spec (where no library has the function, route X says
   `none` and route S and P take its place).
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library); ruff, gcc and node run when installed.
5. Before handing in, run `sh tools/lint.sh` for the changed languages and correct each finding.
   The gate runs `sh tools/lint.sh --all`; a missing lint tool is an error.
   Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
8. The Perl dist `perl/` (Math::RiceMath::Knots) is a pure-Perl port with no runtime dependency outside the Perl core (tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.
9. The MATLAB/Octave functions (`ricemath.knots`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `KNOTS`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
12. The Java package `java/` calls the C library with the Foreign Function and Memory API only (no JNI, no third-party package); Java rows edit only `java/` and the Java steps of `tools/gate.sh`, keep `javac -Xlint:all -Werror`, the plain-`main` tests and `javadoc -Xdoclint:all` green, and add no test framework.
13. The C# package `csharp/` calls the C library with source-generated `LibraryImport` only (no third-party package); C# rows edit only `csharp/` and the C# steps of `tools/gate.sh`, keep the build with warnings as errors, `dotnet format --verify-no-changes` and the console tests green, and add no test package.

12. Ada rows edit only `ada/` (the document row also `docs/ada.md` and `README.md`).
    The crate has no library dependency; tests use AUnit. Keep the Ada steps of
    `tools/gate.sh` green. Write a lint exception as
    `pragma Annotate (GNATcheck, Exempt_On, "rule", "reason");` and end its
    smallest scope with `pragma Annotate (GNATcheck, Exempt_Off, "rule");`.
    Keep exact integer types. Use `SPARK_Mode => On` except for float arithmetic;
    each `Off` unit needs a one-line reason. Build only under `target/ada`.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, routes, rows, later work |
| `src/error.rs`, `src/pd.rs`, `src/braid.rs`, `src/poly.rs` | The shared API: the error type, the diagram type `PdCode` with `Roles` and its edits, the braid word type, the exact result types (seed; rows do not edit) |
| `src/diagram.rs`, `src/braids.rs` | The component count, the writhe, the linking number, the braid closure and the exponent sum (seed) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures and method |
| `tests/common/` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The oracle formulas (Python integers, sympy) and the fixture generator |
| `tools/lint/` | Lint standard v1: configuration, `check_lints.py`, the baselines |
| `spec/` | One spec per function module |
| `docs/` | Generated reports (made by rows) |

## C library error details
The last argument of each fallible C function is caller-owned `detail`; null is allowed.
`rm_knots_error_kind`, `rm_knots_error_kind_name` and `rm_knots_version` have no detail argument.
Carry errors as `Fault`, using `fault_of` for core calls and `fault_at` for struct builds; end with `finish`.
Order: null checks, struct reads and builds, core call, outputs on success, detail, return.
The code identifies the C argument; `field` identifies its core name, such as `crossings` or `letters`.
Write the whole detail once after panic handling; success clears it. Store no error state between calls.
Host no_std check: `cargo rustc --offline --locked -j 2 -p ricemath-knots-capi --no-default-features --lib --crate-type rlib`.

## Language folders kotlin, php, swift and vb
Each folder has its package, its tests, its page and its own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

`cargo test --offline` must also pass in a fresh clone where `tools/parts.py --write` never ran. A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); it never uses `include_str!` or read_to_string on a joined file. A test that reads files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
