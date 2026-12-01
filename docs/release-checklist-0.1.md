# Release checklist 0.1.0 (ricemath-knots)

The owner does these steps. Nothing is published, tagged or pushed by the row that wrote this file.
Run each command from the repository root. The "expected" outputs of the owner steps were not
produced in that row, unless the section "Commands run in this row" shows them.

## Owner steps

### 1. Licence check

    grep -e '^license' -e '^publish' Cargo.toml
    ls LICENSE-APACHE LICENSE-MIT NOTICE

Expected: `license = "MIT OR Apache-2.0"` and `publish = false`; the three file names with no error.
Read `NOTICE` and `PROVENANCE.md` and check that they are still true.

### 2. Review of the package list

    cargo package --list --allow-dirty --offline

Expected: one file name per line. It must show `tests/fixtures/exact.tsv`, `tests/fixtures/MANIFEST`,
`tests/common/mod.rs`, `examples/validation_report.rs`, `docs/validation-report.json`,
`Cargo.lock`, `CITATION.cff`, `LICENSE-APACHE`, `LICENSE-MIT` and `NOTICE`.

**This command has not been run yet (see below). Do this step before any later step.**

Also decide whether the internal files belong in the public package: `AGENTS.md`, `CLAUDE.md`,
`PLAN.md` and `docs/worker-notes/`. `Cargo.toml` has no `include` or `exclude` key.

### 3. Remove the publish guard

Delete the line `publish = false` and its comment in `Cargo.toml`. In the test `version_is_set` of
`src/lib.rs`, delete the assertion of that line and its comment; without this the test fails. Update
the status text of `README.md`, `PLAN.md` and `CHANGELOG.md`. Then run and commit:

    tools/gate.sh

Expected last line: `GATE GREEN`.

### 4. Dry run of the publish (needs the network)

    cargo publish --dry-run

Expected: the package is built and verified, and the output ends with
`warning: aborting upload due to dry run`.

### 5. Tag

    git tag -a v0.1.0 -m "ricemath-knots 0.1.0"
    git tag -l v0.1.0

Expected: no output from the first command; `v0.1.0` from the second.

### 6. Push

    git push origin HEAD v0.1.0

Expected: the branch is updated and a line with `[new tag]` and `v0.1.0 -> v0.1.0`.

The upload itself (`cargo publish`) is the owner's own action after these steps.

## Decisions open for the owner (from PLAN.md)

Adjustments to the plan row DISC-6, to confirm:

1. No `f32`/`f64` and no `Float` trait: every invariant is an exact integer or polynomial; no `libm`
   and no dependency.
2. HOMFLY-PT is fixed at at most 20 crossings and the exponent window of `Poly2` (`v` in -32..=31,
   `z` in -12..=19); a result outside the window is `Error::NoValue`.
3. The Alexander and Conway polynomials and the determinant are for knots only in 0.1.
4. Fox colourings, the mirror image, Seifert circles and the alternating test are added.
5. KnotInfo and Knot Atlas data are not used.

Knot table licence: the licences of KnotInfo and Knot Atlas were not read. A later table import needs
the owner's licence decision first.

Later, not in 0.1: DT and Gauss codes as input (they need a planar realization step); link diagrams
with crossing-free components; the multivariable Alexander polynomial; the Kauffman two-variable
polynomial; Khovanov homology; faster bracket algorithms (tree width); the Burau and
Lawrence-Krammer representations as functions; knot tables (owner licence decision); the Python
package, calculator pages, a C ABI and other languages, the platform matrix.

## Commands run in this row

### `cargo package --list --allow-dirty --offline`

**Not run: no result.** The worker session refused the command twice (it needed an approval that
nobody can give there), so there is no output and no last line to record.

What is known without it, from `git ls-files` and `Cargo.toml` (this is not the result of the
command): the files that the tests and the example read (`tests/common/mod.rs`,
`tests/fixtures/exact.tsv`, `tests/fixtures/MANIFEST`, `docs/validation-report.json`) are tracked,
and no `include` or `exclude` key leaves a file out. Step 2 must confirm this.

### `tools/gate.sh`

Exit code 0. Last lines:

    == no_std build for a microcontroller target (thumbv7em-none-eabihf)
       Compiling ricemath-knots v0.1.0
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.76s

    GATE GREEN

(The path after the crate name is left out.)
