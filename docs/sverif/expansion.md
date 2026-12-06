# Expansion after release 0.1

This is a scoped proposal, not a change to the release plan or an implementation promise.
The inputs are PLAN.md (scope, later list, C1–C9), PROVENANCE.md, docs/sverif/dod.md,
the 14 spec files, and the public exports and type signatures. The catalog information
available here identifies only DISC-6; no other shelf identifier is inferred.

SKIPPED: external source downloads, pinned sympy documentation and neighboring module
docstrings; this run permits no network except tests. No external text, knot program,
table data or upstream implementation was read. Source and licence entries below record
PROVENANCE.md, not a fresh external licence audit. Books and papers are mathematical
citations only (as published, read: none, locator: missing); their text is not licensed
for copying by this proposal. sympy 1.14.0 is recorded as BSD-3-Clause and is proposed
only as an independent value oracle, never a runtime dependency or a source-code port.
No new source is authorized here. Before using another source, check its licence and
record it in PROVENANCE.md in a separately scoped row.

The current specs already implement Burau matrices, Arf, adequacy, composite Fox
colourings, kink removal and the braid-index lower bound. These are excluded from
new candidates despite the stale Burau entry in PLAN.md (dod.md D1.9). BraidWord
already has inverse(); a new inverse function would duplicate it.

## Candidate scope and estimates

Each table row includes a sketch, not an approved signature. New types below need a
separate fixed-capacity design before implementation. All checked arithmetic failures
return NoValue; invalid inputs use named InvalidInput errors. No allocation, dependency,
unsafe code, table values or changed Petri net is proposed.

Sizing unit M means one task with at most 40 minutes of model writing, plus separate
test work. An ordinary Rust function with spec, independent oracle and generated
fixtures takes 1–2 M rows. B adds at least 6 M rows per candidate for C, wasm, Go pure,
Go cgo, ctypes and pyo3, including exact replay and error parity. Thus a 1–2 M core
candidate costs at least 7–8 M at that binding bar; a new ABI type can cost more.
pyo3 is conditional: dod.md D5.15 treats absent surfaces as unavailable, not failures.
If pyo3 needs a new dependency, the owner must approve it first. Other existing ports
need a separate owner decision on inclusion; these estimates do not silently include them.
Large topics below are discovery envelopes split into M rows, never one oversized task.
X=none always requires O plus independent S and P checks, not a call to the Rust core.
All fixtures must come from tools/oracle with MANIFEST updates in an authorized oracle row.
Every new test must finish in under one minute; generated cases must be bounded accordingly.

| ID / kind | Name and Rust signature sketch | User reason and source | Source / licence and data | Oracle routes | Size (core; bindings) | Needs and scope decision |
|---|---|---|---|---|---|---|
| C1 Convenience | `jones_from_braid(b: &BraidWord) -> Result<LaurentPoly, Error>` | Users holding braid words avoid writing closure plumbing; spec/braids.yaml + spec/bracket.yaml. | Jones (1985, 1987), Birman book; citation only; no data. | O: independent closure + state sum; S: Temperley–Lieb; X: none; P: braid/Markov identities within limits. | 1–2 M; +B. | No new tools/types; propagate closure failures and the 24-crossing cap. Draft below. |
| C2 Convenience | `linking_matrix(pd: &PdCode, out: &mut [i32]) -> Result<usize, Error>` | Multicomponent users need all pairwise linking numbers together; spec/diagram.yaml. | Rolfsen book; citation only; no data. | O: crossing-sign sums; S: signed braid strand tracking; X: none; P: symmetry, zero diagonal, mirror negation. | 1–2 M; +B. | Caller buffer, row-major order; no new tools or types. Draft below. |
| C3 Convenience | `seifert_genus_upper_bound(pd: &PdCode) -> Result<usize, Error>` | Users need a diagram-derived genus bound without mistaking it for minimal knot genus; spec/moves.yaml and dod.md D2.20. | Seifert (1935); citation only; no data. | O: oriented smoothing graph; S: braid strand count; X: none; P: kink and mirror invariance of this bound. | 1–2 M; +B. | Knot-only; never claim an exact knot genus. No new tools/types. Draft below. |
| C4 Convenience | `braid_power(b: &BraidWord, exponent: i32) -> Result<BraidWord, Error>` | Repeated words should not require manual reversal and capacity checks; spec/braids.yaml, Artin group topic. | Artin (1925, 1947), Birman book; citation only; no data. | O: signed word concatenation; S: free-group action; X: none; P: power/inverse and exponent-sum laws. | 1–2 M; +B. | Use existing inverse; raw word cap 64; no reduction promised. Draft below. |
| S1 Sibling | `pd_from_dt(code: &[i16]) -> Result<PdCode, Error>` | Users import compact diagram encodings; PLAN.md later-input topic. | Rolfsen book; citation only; caller encodings, no knot table. | O: independent realization; S: rotation-system reconstruction; X: none; P: PD round trips. | 4–6 M; +B after design. | PLAN explicitly defers planar realization; reason still holds. Fix DT sign/orientation convention, ambiguity and rejection rules; no new tools assumed. |
| S2 Sibling | `pd_from_gauss(code: &[i16], signs: &[i8]) -> Result<PdCode, Error>` | Traversal data should become validated PD inputs; PLAN.md later-input topic. | Rolfsen book; citation only; caller encodings only. | O: realization; S: independent face enumeration; X: none; P: traversal round trips and nonrealizable refusals. | 4–6 M; +B after design. | PLAN explicitly defers planar realization; still applies. Decide component delimiters, signs and uniqueness; no new dependency. |
| S3 Sibling | `with_free_components(pd: &PdCode, count: usize) -> Result<LinkDiagram, Error>` | Split unknots cannot be represented by the existing PD alone; PLAN.md later crossing-free components. | Lickorish book; citation only; no data. | O: split-union state sum; S: algebraic loop factors; X: none; P: component and split-union laws. | 4–8 M; +B and ABI redesign. | PLAN gives only scope deferral, no detailed reason. Fixed PdCode/API incompatibility still requires owner design; new fixed-capacity type, no tool requirement. |
| S4 Sibling | `multivariable_alexander(pd: &PdCode, out: &mut [MultiTerm]) -> Result<usize, Error>` | Link users need component-specific Alexander information; PLAN.md adjustment 3 and later list. | Alexander (1928), Rolfsen book; citation only; sympy 1.14.0 BSD-3-Clause oracle only. | O: multivariable Fox minors; X: sympy determinants; P: unit-equivalence and component permutation. | 6–10 M; +B and new ABI type. | Knot-only 0.1 deferral still applies. Research normalization, split-link zero and exponent vectors; fixed sparse capacity, no dependency assumed. |
| S5 Sibling | `kauffman_polynomial(pd: &PdCode) -> Result<Poly2, Error>` | A second two-variable invariant complements HOMFLY-PT; PLAN.md later topic. | Kauffman (1987), Lickorish book; citation only; no data. | O: defining skein recursion; S: separately derived state model; X: none; P: mirror and specialization identities. | 5–8 M; +B. | PLAN gives only scope deferral. Cost and exponent window still need research; choose convention and prove Poly2 fits or design another type. |
| S6 Sibling | `khovanov_ranks(pd: &PdCode, out: &mut [GradedRank]) -> Result<usize, Error>` | Users may need homological information beyond Jones; PLAN.md later topic. | Lickorish book is background only, citation only; a direct homology source is not approved yet; no data. | O: cube differential and ranks; S: independent small chain complexes; X: none until approved; P: graded Euler characteristic. | 8–16 M discovery envelope; +B and ABI type. | PLAN gives only scope deferral. New source licence/provenance approval, grading and torsion decision required; integer storage and exponential work remain unresolved. |
| S7 Sibling | `jones_with_decomposition(pd: &PdCode, bags: &[Bag]) -> Result<LaurentPoly, Error>` | Larger sparse diagrams need less work than exhaustive states; PLAN.md later tree-width algorithms. | Kauffman (1987) defines the invariant; citation only; no approved decomposition algorithm source or data. | O: exhaustive small state sums; S: Temperley–Lieb for closures; X: none; P: agreement across valid decompositions. | 6–12 M discovery envelope; +B and decomposition API. | PLAN gives only scope deferral. Research/licence-check an algorithm source, validate bags and set memory bounds; do not promise raised limits yet. |
| S8 Sibling | `lawrence_krammer(b: &BraidWord, out: &mut [Poly2]) -> Result<usize, Error>` | Users need a faithful representation beyond Burau; PLAN.md later topic. | Birman and Ordering Braids books are background only, citation only; no direct representation source checked; no data. | O: generator matrices after research; S: independent symbolic multiplication; X: none pending source check; P: braid relations and inverse products. | 6–10 M; +B and matrix ABI design. | PLAN gives only scope deferral. New source approval, two-variable convention, workspace and term bounds required; dense 16-strand storage exceeds a small stack. |
| A1 Adjacent | `smith_normal_form(a: &[i64], rows: usize, cols: usize, out: &mut [i64]) -> Result<(), Error>` | Integer presentation matrices support link-module and homology work; spec/coloring_mod.yaml finite-module topic. | Fox (1962) is context only, citation only; no approved normal-form algorithm source; no data. | O: integer row/column operations; X: sympy 1.14.0 BSD-3-Clause after documentation check; P: divisibility and determinantal divisors. | 4–8 M; +B only if owned here. | Own in an exact-integer linear-algebra catalog crate, not DISC-6; catalog ID unavailable here. Owner must assign it; new source research, bounded workspace, no cross-crate dependency without approval. |
| A2 Adjacent | `lookup_knot(id: &str) -> Result<PdCode, Error>` | Users may want named examples rather than construct diagrams; PLAN.md later knot tables. | KnotInfo / Knot Atlas: own terms unchecked; no version pinned, no permission or data imported. | O: regenerate diagram invariants independently; X: none; P: validate generated diagram conventions, not table identity. | 2–4 M discovery, then separately size data work; +B if retained. | Candidate for a separately licensed table/catalog package, outside DISC-6 computational core; shelf ID requires owner assignment. PLAN explicitly requires owner licence decision; still blocks import. Identity oracle and data rights unresolved. |

## Draft execution and acceptance

Only C1–C4 have draft specs in proposed/. They use existing public types and definitions,
so implementation can start after the API decisions in the ranking, without acquiring
another mathematical algorithm source. The other candidates remain discovery work;
this proposal does not pretend to supply unread formulas or checked data licences.

Each draft follows all 13 fields of spec/*.yaml with status proposed. Fixture and test
paths are future targets, not new files created by this row. The draft validation entries
name future Rust Given/When/Then tests and edge cases; independent generators precede
fixture writes. Do not add these specs to spec/ until a separately authorized implementation
row supplies the function, tests, oracle and fixtures. Shared exports and each binding
require separately scoped rows rather than violating the one-module rule.

Given this document, when its candidate table is counted, then C1–C4, S1–S8 and A1–A2
supply 14 candidates with the required fields. Given proposed/, when its top-level keys
are compared with spec/diagram.yaml, then its four YAML files match the spec field set
and have status proposed. Given the diff, when scope is checked, then product changes
are additions under docs/sverif/ only; the required worker record is the explicit
session-level exception under docs/worker-notes/. Given the configured gate, when run
with run-local temporary/cache directories, then success requires exit 0 and GATE GREEN.
These are document checks; no project code or test list is changed.

Validation on this row: document counts, YAML parsing, field parity, ranking and diff
whitespace checks passed. The configured gate passed through the Excel checks and XLL
build/lints, then exited 1 because Wine could not create its server in a read-only
runtime directory. A run-local runtime override failed identically. GATE GREEN was
not reached; the XLL Wine harness and a successful full-gate run remain unverified.

## Ranked candidates and decisions before work starts

1. C1 — jones_from_braid ([draft](proposed/jones_from_braid.yaml)): accept closure-first errors, including untouched strands, and keep the existing 24-crossing limit; 1–2 M +B.
2. C2 — linking_matrix ([draft](proposed/linking_matrix.yaml)): approve row-major buffer, zero diagonal, component ordering and unchanged buffer on short input; 1–2 M +B.
3. C3 — seifert_genus_upper_bound ([draft](proposed/seifert_genus_upper_bound.yaml)): approve knot-only domain and the explicit diagram-bound name; 1–2 M +B.
4. C4 — braid_power ([draft](proposed/braid_power.yaml)): approve raw concatenation semantics, including rejection of an over-capacity power even if algebraically trivial; 1–2 M +B.
5. S3 — with_free_components: choose a new diagram type and migration of all affected invariant/binding contracts before coding; 4–8 M +B.
6. S1 — pd_from_dt: fix signed DT convention and planar realization/rejection rules before 4–6 M +B.
7. S2 — pd_from_gauss: fix orientation/component encoding and realization/rejection rules before 4–6 M +B.
8. S4 — multivariable_alexander: decide normalization, component order, zero cases and sparse capacity before 6–10 M +B.
9. S7 — jones_with_decomposition: approve algorithm source and fixed workspace, then split 6–12 M +B; no raised crossing cap is promised.
10. S5 — kauffman_polynomial: decide normalization, recursion bounds and suitability of Poly2 before 5–8 M +B.
11. S8 — lawrence_krammer: approve a direct source and bounded matrix storage before 6–10 M +B.
12. A1 — smith_normal_form: assign the exact-integer catalog owner and approve research; do not add a dependency here; 4–8 M excluding consumer integration.
13. S6 — khovanov_ranks: approve direct sources, coefficients/torsion and grading before discovery split into 8–16 M +B.
14. A2 — lookup_knot: decide data rights, version, identity oracle and catalog owner before any download/import; 2–4 M discovery only.
