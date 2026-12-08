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
`tests/common/mod.rs`, `examples/validation_report.rs`, `Cargo.lock`, `CITATION.cff`,
`LICENSE-APACHE`, `LICENSE-MIT` and `NOTICE`. The `include` key of `Cargo.toml` leaves out the
internal files (`AGENTS.md`, `CLAUDE.md`, `PLAN.md`, `docs/worker-notes/`); the gate step of the
section "crates.io package" checks the list.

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

## crates.io package

`Cargo.toml` has an `include` list. The gate step `crates.io package: file list and size` runs
`cargo package --list --allow-dirty --offline`. It fails on a path that is not allowed, on a missing
`Cargo.toml`, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` or `src/lib.rs`, and on a gzip archive
larger than 5000000 bytes. Its output line in the gate run of this row:

    crates.io package: 87 files, archive 169809 bytes

Extra paths (outside `src/`, `tests/` and `examples/`), each read by a test:

- `docs/guide/**`: `tests/doc_examples.rs` (reads `docs/guide/index.md` and each guide page).
- `spec/**`: `tests/sverif.rs` (reads each file of `spec/`).
- `tools/gate.sh`: `tests/lint_standard.rs` and `tests/fn_docs_lint.rs` (`include_str!`).
- `tools/lint/check_fn_docs.py`: `tests/fn_docs_lint.rs` (runs the script).

Because `tools/gate.sh` is an allowed extra path, the tests of `.github/workflows/gate-prerequisites.mjs`
prove the rejection of an extra path with `tools/lint/run.sh` and `PLAN.md`.

### Trusted publishing (owner, after the first publish by hand)

1. crates.io: open the crate `ricemath-knots`, Settings, Trusted Publishing. Add GitHub with
   repository `ricemath/ricemath-knots-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: repository Settings, Environments, add the environment `crates-io` with required
   reviewers.
3. A later version: set the version in `Cargo.toml`, keep `tools/gate.sh` green, push the tag
   `v<version>`. The workflow `.github/workflows/release.yml` checks the tag, runs the gate and
   `cargo publish --dry-run --locked`, and publishes only when the version is not on crates.io.
   It has never run.

### Proof of the packed folder

**Not run: no result.** In the worker session a direct `cargo package --allow-dirty --offline`
needed an approval that nobody can give there, so there is no last line of `cargo package` and no
last line of `cargo test --offline` in a copy of `package/ricemath-knots-0.1.0/`. The owner runs:

    cargo package --allow-dirty --offline
    tmp="$(mktemp -d)"; cp -r target/package/ricemath-knots-0.1.0 "$tmp"/
    (cd "$tmp/ricemath-knots-0.1.0" && cargo test --offline); rm -r "$tmp"

Expected: `cargo package` ends with a `Packaged` line; `cargo test` ends with `test result: ok.`
lines only. A test that fails because a file is not in the package needs one more `include` path.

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
