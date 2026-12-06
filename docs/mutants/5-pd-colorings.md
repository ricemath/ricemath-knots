Previously uncaught: 28; killed by this row: 0; equivalent: 28.

The packet's 28 mutations preserve the public API result. A surviving mutation
is not claimed as killed merely because a test exercises its location.
Locations below are the packet coordinates, unchanged in production code.
Earlier reports disagree on the two Seifert array mutations; this report uses
the public contract and the code argument below rather than their claimed kills.
No production source, fixture, dependency or task plan is changed.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| alexander.rs:64:46 | `-` to `+` | Equivalent: MINOR grows from 19 to 21, but accepted minors still have size at most 19. |
| alexander.rs:64:46 | `-` to `/` | Equivalent: MINOR grows to 20, while every matrix operation is restricted to the accepted minor size. |
| alexander.rs:83:22 | `-` to `/` | Equivalent: the added final pivot iteration has no rows below it and its updated previous pivot is unused. |
| alexander.rs:252:40 | `-` to `+` | Equivalent: last+first and last-first have the same parity. |
| alexander.rs:258:56 | `-` to `+` | Equivalent: the longer slice adds only zeros after the last nonzero coefficient. |
| colorings.rs:307:16 | `>` to `>=` | Equivalent: the extra modular square after exp reaches zero is unused and the reduced base square fits u32. |
| colorings.rs:317:15 | `>` to `>=` | Equivalent: exp=0 executes one empty iteration and the existing post-shift break returns the same accumulator. |
| colorings.rs:410:18 | `*` to `+` | Equivalent: p+p <= p*p delays the shortcut, and all smaller divisors have already been removed when it eventually fires. |
| colorings.rs:410:18 | `*` to `/` | Equivalent: p/p=1 disables the shortcut, but trial division still reaches every remaining prime factor. |
| colorings.rs:445:16 | `<` to `<=` | Equivalent: the extra pivot search has an empty row or column range and breaks immediately. |
| colorings.rs:464:75 | `+` to `*` | Equivalent: the extra pivot row is processed using its captured copy and then discarded, with modular products bounded below 2^32. |
| colorings.rs:476:64 | `+` to `*` | Equivalent: clearing the processed pivot entry at every rank cannot affect subsequent searches, which exclude that row and column. |
| dehornoy.rs:275:36 | `>` to `>=` | Equivalent: validated braid letters and handle replacements are nonzero. |
| dehornoy.rs:326:51 | `>` to `>=` | Equivalent: BraidWord rejects zero letters. |
| moves.rs:90:39 | `+` to `*` | Equivalent: find returns the omitted label 128 as a fixed root, which preserves connectivity in its directed smoothing cycle. |
| moves.rs:90:39 | `+` to `-` | Equivalent: omitted consecutive labels 127 and 128 lie on distinct Seifert circles, so each directed smoothing cycle still has at most one fixed root. |
| moves.rs:142:57 | `&&` to `||` | Equivalent: every validated label has exactly two ends, so either end count equals one exactly when both do. |
| pd.rs:177:34 | `%` to `+` | Equivalent: the outer remainder modulo 4 makes (o%4+1)%4 equal to (o+4+1)%4. |
| pd.rs:216:14 | `%` to `+` | Equivalent: a head at under-out forces a tail at under-in on the next step, so the remaining guard rejects that walk too. |
| pd.rs:216:31 | `%` to `+` | Equivalent: a tail at under-in follows a head at under-out, which the remaining guard rejects on that closed walk. |
| pd.rs:219:42 | `%` to `+` | Equivalent: the outer remainder makes (h%4+2)%4 equal to (h+4+2)%4. |
| pd.rs:228:29 | `>` to `==` | Equivalent: consecutive labels either close the walk or fail the label check before k can reach 2n. |
| pd.rs:228:29 | `>` to `>=` | Equivalent: at k=2n the next label must close or fail the consecutive-label check first. |
| pd.rs:243:42 | `%` to `+` | Equivalent: the outer remainder makes (h%4+2)%4 equal to (h+4+2)%4. |
| pd.rs:807:23 | `||` to `&&` | Equivalent: unique outgoing ids and the final same check require one nonzero successor per pair, so zero ids still force rejection. |
| pd.rs:807:33 | `||` to `&&` | Equivalent: unique outgoing ids and the final same check require as many nonzero successor slots as pairs, rejecting repeated incoming ids and zeros despite the weaker guard. |
| `src/poly.rs:421`, `LaurentPoly::checked_mul` | `||` to `&&` | With exactly one zero operand the convolution performs no coefficient operations, `used` is the nonzero length minus one, and `build` returns canonical zero before checking exponents or capacity. |
| `src/poly.rs:432`, `LaurentPoly::checked_mul` | `-` to `/` | Rust precedence changes `self.len + other.len - 1` to `self.len + other.len / 1`, adding one zero slot after the last product coefficient, which fits the 256-slot scratch buffer and is trimmed by `build`. |

For Seifert counting, an omitted parent entry is an immutable root: `find`
returns its label and `unite` cannot update it. Smoothing defines disjoint
directed cycles on edge labels. Fixing at most one root on each such cycle
preserves its connectivity and its single counted representative. The omitted
last two labels are consecutive on an oriented component: they are opposite
ends of one crossing strand. The two smoothing arcs at a classical planar
oriented crossing belong to distinct Seifert circles (otherwise the resulting
oriented simple closed plane curve would have incompatible local sides).
Thus labels 127 and 128 are on different cycles. Reducing storage by two still
omits at most one parent entry per cycle; it does not change the count.

For `pd::successors`, there are two incoming/outgoing pairs per crossing.
Unique outgoing ids plus the final equality of nonzero incoming and outgoing
supports force exactly that many distinct nonzero incoming slots. Weakening
either early disjunction therefore still rejects zero and duplicate ids.
The reason string and argument name remain the same at the public boundary.

## Timeout audit

A storage capacity is not an iteration budget. These assessments concern the
mutated loops; they do not allege that the original algorithms fail to terminate.
No production change is made in response to a timeout.

| Location | Mutation | Iteration limit and termination assessment |
|---|---|---|
| colorings.rs:302 | `>` to `==` | No counter: exp=0 satisfies the mutated condition forever because shifting zero leaves zero; positive exponents instead skip the loop. |
| colorings.rs:302 | `>` to `>=` | No counter: zero exp continues shifting to zero forever. |
| colorings.rs:414 | `%` to `+` | No counter: after the shortcut sets prime=remaining, their positive sum skips division and the outer loop can repeatedly retain the same remaining value. |
| colorings.rs:414 | `%` to `/` | No counter: at remaining=prime the quotient is one, division is skipped, and the outer shortcut repeatedly resets prime to unchanged remaining. |
| colorings.rs:414 | `==` to `!=` | No explicit counter: each inner step divides remaining by prime; for an initial factor 2 of an even composite, the mutated condition skips division and the outer loop can stall at the shortcut. |
| colorings.rs:429 | `+=` to `*=` | No counter: prime starts at 2 and remains 2, so an odd remaining composite can repeat forever. |
| colorings.rs:481 | `+=` to `*=` | No counter: rank starts at zero and stays zero; a surviving pivot can repeat indefinitely. |
| dehornoy.rs:52 | handle to Some((0,0)) | No iteration counter in reduce_buf; a fixed handle can keep returning after the word is empty. |
| dehornoy.rs:52 | handle to Some((0,1)) | No iteration counter; buffer capacity bounds word length, not handle rewrites. |
| dehornoy.rs:52 | handle to Some((1,0)) | No iteration counter; an invalid fixed handle can repeatedly preserve the word. |
| dehornoy.rs:52 | handle to Some((1,1)) | No iteration counter; a fixed handle need not reduce the word or exceed capacity. |
| dehornoy.rs:100 | `+` to `-` | No iteration counter in reduce_buf; a malformed rewrite has no enforced progress bound. |
| moves.rs:148 | `==` to `!=` | No counter: a self-parent no longer stops find and repeats forever. |
| pd.rs:191 | `==` to `!=` | No counter: a self-parent no longer stops the pieces helper and repeats forever. |
| pd.rs:243 | `/` to `%` | Bounded: assign marks an unassigned head slot each iteration and stops at a previously marked slot or missing slot. |
| pd.rs:243 | `*` to `+` | Bounded: the same finite head-slot marking bounds assign. |
| pd.rs:593 | `<<` to `>>` | next_edge itself has no loop; callers may follow an incorrect successor cycle without an iteration budget. |
| pd.rs:597 | `-` to `/` | next_edge itself has no loop; callers may follow an incorrect successor cycle without an iteration budget. |

## Regression contracts

The merged tests in `tests/mutants_5_pd_colorings.rs` are preserved. Their
scenarios independently enumerate composite colourings, walk component boundaries,
reject malformed oriented ids, normalize stabilized unknots, count Seifert
circles at capacity and check order/Burau sign boundaries. Two additional
scenarios use exact polynomial algebra:

- Given a zero polynomial and extreme exponents, when multiplied in either
  order, then the product is canonical zero
  (`zero_product_ignores_unrepresentable_exponent_sum`).
- Given `(1+x)` and `(1-x)` with opposite exponent shifts, when multiplied,
  then the product is `1-x^2`, including its interior zero coefficient
  (`multiplication_preserves_the_full_convolution_span`).

These tests characterize observable boundaries; equivalent mutants cannot
provide the requested failing-before witness. Production changes would be
needed to impose iteration budgets, which this test-only row does not authorize.

## Validation

The exact location-and-operator filter selected all 28 packet mutations with
cargo-mutants 27.1.0: **28 tested, 28 missed, no caught mutants or timeouts**,
in eight minutes; the follow-up with all merged tests preserved repeated
the same result in five minutes. Every MISSED entry has its own equivalence row above,
including both Seifert array mutations. Tests ran with `--lib` and the five
`mutants_1_colorings_pd`, `mutants_2_poly_moves`, `mutants_3_pd_alexander`,
`mutants_4_poly_braids`, and `mutants_5_pd_colorings` integration targets.
The run used two workers, a 15-second test timeout, and test/dev debug
information disabled through environment variables; production code was unchanged.

The unfiltered command selected 789 mutations. Its baseline passed (34 seconds
build, 10 seconds tests), but the sweep was interrupted; no complete unfiltered
result is claimed. A first attempt with a five-second timeout had timed out on
the unmutated baseline and therefore tested no mutants. The complete packet
run above is the evidence for the 28 classifications, rather than that attempt.

All nine tests in the final focused target pass in 1.68 seconds total; the
two added polynomial tests finish below the timer's displayed precision.
The gate passed workspace tests and doctests, host no_std tests,
Rust lint checks, documentation, embedded builds and C smoke checks. Its first
run stopped because staticcheck's default cache is read-only. A rerun of the
unchanged gate uses `XDG_CACHE_HOME` under `target/`.
The cache-adjusted gate passed Go race tests and cross-builds, all 2,827
Perl tests, WebAssembly replay (2,410 rows), 80 Python tests, MATLAB/Octave
(`run_tests: 0 failed`), all 13 Excel tests, and XLL compilation/static analysis.
It then exited 1 at the XLL Wine harness: Wine could not create its server
directory on the read-only filesystem. No `GATE GREEN` result is claimed and
no gate check was weakened. That runtime check remains unverified here.

The requested complete unfiltered 789-mutation audit remains unfinished;
its build/test cost did not fit this session. Consequently the packet audit
is complete, but this report does not claim the full task's validation is complete.
No production defect was demonstrated, and no production fix is proposed.
