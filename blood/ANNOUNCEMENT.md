Status: draft for the owner. Not posted.

Before a post, the owner checks:

- The repository is public.
- The tag or commit of the install line exists (`TAG-OR-COMMIT` below is still open; `git tag -l` shows no Blood tag at this head).
- The rules of the venue were read again on the day of the post.
- The Blood version of the text is still the tested one (0.0.25).

## Venues

Read in this run: the compiler and this repository only. No web page was read in this run, because the run is offline.

### Blood project (github.com/anomalyco/blood)

- **Name:** Blood project, the compiler and its repository.
- **Link:** https://github.com/anomalyco/blood
- **What it is:** The home of the Blood compiler. `blood guide packages` names no posting place in it.
- **Who may post:** not read in this run.
- **Posting rules:** not read in this run.
- **Account needed:** not read in this run.
- **Form wanted (length, title, tags):** not read in this run.
- **Date read:** not read in this run.

### Blood README, contribution rules, discussions, package list, chat or forum

- **Name:** the Blood project's README, contribution rules, discussions, list of packages, and any chat or forum it links.
- **Link:** not read in this run (the run cannot read web pages).
- **Posting rules:** not read in this run.
- **Date read:** not read in this run.

### General news of programming languages

- **Name:** none named by the Blood project in this run.
- **Status:** not read in this run. No venue is added, because no page of the Blood project that was read names one.

### `blood guide packages` (read in this run)

- **Link:** local command output, `blood guide packages`, compiler `blood 0.0.25`.
- **What it says:** a Blood package is added from a Git address with `blood pkg add github:owner/repo@v1.0.0` (a Git tag or a 40-hex SHA). It names no posting place.
- **Date read:** 2027-01-01.

### The repository itself

- **Name:** ricemath-knots, the repository that holds the package.
- **Link:** https://github.com/ricemath/ricemath-knots
- **Who may post:** not read in this run.
- **Account needed:** not read in this run.

## Texts

### Short text (at most 280 characters)

Knots for Blood: a native Blood package with no C code and `caps: []`. It finds knot invariants such as the Alexander and Jones polynomials. Each ported function gives the same results as the Rust library in its tests. Blood 0.0.25, pre-alpha. Licence: MIT or Apache-2.0.

### One paragraph

The package ricemath_knots is now in Blood. It is a native Blood package: it calls no C library and no Rust library, it needs no capability (`caps: []`), and it has no C code. It tells facts about knots and braids, such as the Alexander polynomial, the Jones polynomial, the HOMFLY polynomial, the writhe and the linking number. Each ported function gives the same results as the Rust library, and a test of the package checks them against a table that the Rust library wrote. The port has 31 functions documented in blood/README.md; the number forms with the endings _ratio, _i64, _u and _propagate are not in Blood yet. The package is tested with Blood 0.0.25 only. Blood is pre-alpha, and this package is young. The licence is MIT or Apache-2.0. To add it, run `blood pkg add github:ricemath/ricemath-knots@TAG-OR-COMMIT --path blood/knots`. Report a fault on the issues page of the repository.

### Long text

Title: ricemath-knots now has a native Blood package

Knots for Blood is a library that tells facts about knots and braids. You give it a flat drawing of a knot as a list of crossings, or a braid as a list of letters. It gives back numbers and polynomials that help tell knots apart.

The package is written in Blood only. It calls no C library and no Rust library, and it has no C code. It needs no capability, so it is declared with `caps: []`. Blood grants it nothing.

Each ported function gives the same results as the Rust library. A test of the package compares them with a table that the Rust library wrote. The repository holds that test.

The package has 31 functions documented in blood/README.md. The number forms with the endings _ratio, _i64, _u and _propagate are not ported, because they need the shared number types as a Blood package.

This package is tested with Blood 0.0.25 only. Blood is pre-alpha. It changes often and is not for production use. This package is young, and its functions may change.

The licence is MIT or Apache-2.0, at your choice.

To add the package, run this line, with TAG-OR-COMMIT replaced by a tag or a full commit of the repository:

blood pkg add github:ricemath/ricemath-knots@TAG-OR-COMMIT --path blood/knots

To report a fault, open an issue on the issues page of the repository.

## Truth list

Each statement of the texts is proved by the file named here, at this head.

- Native Blood package, no C code, `caps: []`, no C library or Rust library called: blood/README.md (intro and Install sections).
- Same results as the Rust library, checked against a table the Rust library wrote: blood/README.md (line 10); blood/check/replay.blood (replay of the Rust comparison table).
- 31 functions documented: blood/README.md (the 31 `###` sections under "Functions"); count taken by `grep` of that file at this head.
- Not ported: blood/README.md, section "Not in this language" (the number forms with _ratio, _i64, _u and _propagate).
- Tested with Blood 0.0.25 only: blood/README.md (the bold line under the title); `blood --version` prints `blood 0.0.25` in this run.
- Pre-alpha and not for production: blood/README.md (bold line under the title).
- Young package: a judgement of the owner; the file that gives the history is CHANGELOG.d/knots-blood-poly.md.
- Licence MIT or Apache-2.0: README.md (footer), LICENSE-MIT, LICENSE-APACHE.
- Install line: blood/README.md, Install section (`blood pkg add github:ricemath/ricemath-knots@TAG --path blood/knots`); the text writes `TAG-OR-COMMIT` in place of `TAG`, because no Blood tag exists in `git tag -l`.
- Compiler pin: blood/README.md, Install section (`blood toolchain use 0.0.25`).
- Fault report on the issues page: README.md (the line "Report a fault or ask a question on the issues page").
- No speed number is in the texts. blood/PERFORMANCE.md gives timings with its conditions; none is used here.
