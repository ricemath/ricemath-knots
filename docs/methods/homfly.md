# Methods of src/homfly.rs

The sources are in `docs/bibliography/functions.toml`. No source named here was read.

## homfly_polynomial

**What.** The HOMFLY-PT polynomial `P(v, z)` of an oriented diagram, as a `Poly2` with a Laurent
window in `v` and `z`, normalised by `P(unknot) = 1`.

**Equation.** The skein relation `v^-1 P(L+) - v P(L-) = z P(L0)`, with `L+`, `L-` and `L0` the diagram
with a positive, a negative and a smoothed (oriented) crossing. Solved for the term at the crossing:

- positive crossing: `P(L+) = v^2 P(L-) + v z P(L0)`,
- negative crossing: `P(L-) = v^-2 P(L+) - v^-1 z P(L0)`.

An unlink of `c` circles has `((v^-1 - v) / z)^(c-1)`. Symbols: `v` and `z` are the two variables; they
have no unit.

**Steps of the code.**

1. The diagram must have at most `MAX_HOMFLY_CROSSINGS = 20` crossings (else `Error::InvalidInput`,
   argument `pd`).
2. A recursion walks with a monomial `term` (coefficient, `v` exponent, `z` exponent) and a count of
   extra circles. It looks for the first bad crossing: it visits the components in order, each from
   its first edge along `next_edge`, and at the first visit to a crossing it is bad when the visited
   edge is the incoming under edge. If there is none, the diagram is descending and is an unlink of
   its components.
3. At a bad crossing the code makes two branches. The switched diagram goes on with `v^2` (positive) or
   `v^-2` (negative) times the term. The oriented smoothing (`PdCode::smoothed`) goes on with `v z`
   (positive) or `-v^-1 z` (negative) times the term, and the circles that the smoothing made are added
   to the count.
4. A leaf with `c` circles in all (components plus extra) adds `term * ((v^-1 - v) / z)^(c-1)` expanded
   by the binomial formula: for `j = 0..=c-1`, the coefficient `(-1)^j C(c-1, j)` at `v^(2j - (c-1))`
   and `z^-(c-1)`, times the term.
5. The leaves are added into one `Poly2` by `Poly2::add_term`.

**Why a descending diagram is an unlink.** This section states it as the premise of the recursion; the
code does not prove it. The register has no source that the row read.

**Range and errors.** At most 20 crossings; up to `2^n` leaves. `Error::NoValue` when an exponent leaves
the `Poly2` window or an `i64` operation overflows.

## braid_index_lower_bound

**What.** A lower bound of the braid index of the link, from the `v` range of the HOMFLY-PT polynomial.

**Equation.** With `vlo` and `vhi` the least and greatest `v` exponent of `P`, the code returns
`(vhi - vlo) / 2 + 1`. The inequality that the braid index is at least this value is published as the
Morton-Franks-Williams inequality; the row does not derive it.

**Steps of the code.** It calls `homfly_polynomial`; the zero polynomial has no `v` range and gives
`Error::NoValue`. It takes `span = vhi - vlo`, divides by 2 with integer division, and adds 1.

**Range and errors.** The errors of `homfly_polynomial` (at most 20 crossings).
