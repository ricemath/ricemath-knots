# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| sympy | 1.14.0 | BSD-3-Clause | documentation | route S (Burau characteristic polynomial) and route X values (`Matrix.det(method="berkowitz")`, `DomainMatrix.rank` over GF(p)), imported by `tools/oracle/formulas.py` |
| Lickorish, An Introduction to Knot Theory; Rolfsen, Knots and Links; Birman, Braids, Links, and Mapping Class Groups; Dehornoy, Dynnikov, Rolfsen and Wiest, Ordering Braids | as published | books (cite) | text | the invariants and the braid order; not read for the seed (`read: none`) |
| Alexander (1928); Jones (1985, 1987); Kauffman (1987); Conway (1970); Freyd et al. (1985); Przytycki and Traczyk (1987); Burau (1936); Artin (1925, 1947); Fox (1962); Seifert (1935); Dehornoy (1997); Przytycki (1998) | as published | papers (cite) | text | the definitions; not read for the seed (`read: none`) |
| KnotInfo, Knot Atlas | not read | own terms, not checked | nothing until the owner records the licence | named by the plan as table data; no table value is used or shipped |
| SnapPy, KnotTheory, Regina, pyknotid | not installed, not read | SnapPy GPL; others not checked | nothing (SnapPy: do not read) | other knot programs; their code was not read |
<!-- parts -->

The Rust code is written new from the mathematical definitions. The method details (the orientation
rule of the PD labels, the planarity check by faces, the relabelling rule, the closure labels, the
handle choice, the limits and the overflow rules) were written in the seed session and checked against
the oracle.

The Python packages were called for values with the system Python of the seed machine (3.14.4). Their
source was not read to write the Rust code or the oracle. The oracle environment `ricemath-oracles`
was not used: it has no sympy, and none of its packages has knot invariants.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL, SnapPy
and any other GPL or LGPL code. Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
of Numerical Recipes, or of any knot program while writing this repository. Nothing was downloaded.
Books and papers are cited with `read: none`.

## Citations

Each citation has a source, a locator and a Read value. `none` means that no source text was read. The
locator is `missing` for every row, because no locator was read.

| Source | Locator | Read |
|---|---|---|
| Rolfsen, *Knots and Links*; Lickorish, *An Introduction to Knot Theory* | missing | none |
| Birman, *Braids, Links, and Mapping Class Groups*; Dehornoy, Dynnikov, Rolfsen and Wiest, *Ordering Braids* | missing | none |
| Artin, *Theorie der Zoepfe* (1925), and *Theory of braids* (1947) | missing | none |
| Kauffman, *State models and the Jones polynomial* (1987) | missing | none |
| Jones, *A polynomial invariant for knots via von Neumann algebras* (1985), and *Hecke algebra representations of braid groups and link polynomials* (1987) | missing | none |
| Alexander, *Topological invariants of knots and links* (1928); Conway, *An enumeration of knots and links, and some of their algebraic properties* (1970) | missing | none |
| Burau, *Ueber Zopfgruppen und gleichsinnig verdrillte Verkettungen* (1936) | missing | none |
| Freyd, Yetter, Hoste, Lickorish, Millett and Ocneanu, *A new polynomial invariant of knots and links* (1985) | missing | none |
| Przytycki and Traczyk, *Invariants of links of Conway type* (1987) | missing | none |
| Fox, *A quick trip through knot theory* (1962); Przytycki, *3-coloring and other elementary invariants of knots* (1998) | missing | none |
| Seifert, *Ueber das Geschlecht von Knoten* (1935); Dehornoy, *A fast method for comparing braids* (1997) | missing | none |
| sympy 1.14.0 (BSD-3-Clause), generator value source only | routes S and X of `tools/oracle/gen_fixtures.py`; documentation only | none |

Licence of the crate: **MIT OR Apache-2.0**, as declared in `Cargo.toml`. See `NOTICE` for third-party material.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
