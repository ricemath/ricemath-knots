# Methods of src/bracket.rs

The sources are in `docs/bibliography/functions.toml`. No source named here was read.

## kauffman_bracket

**What.** The Kauffman bracket `<D>` of a diagram in the variable `A`, normalized so that one circle
gives 1. The diagram with no crossing gives 1.

**Equation.** The diagram has `n` crossings. A state `s` chooses at each crossing the A-smoothing
(joins `(a, b)` and `(c, d)`, weight `A`) or the B-smoothing (joins `(a, d)` and `(b, c)`, weight
`A^-1`):

```text
<D> = sum over the 2^n states s of  A^(#A(s) - #B(s)) * delta^(loops(s) - 1),   delta = -A^2 - A^-2
```

`loops(s)` is the number of circles after all joins.

**Steps of the code.**

1. More than 24 crossings: `Error::InvalidInput` (`pd`). No crossing: return 1.
2. Two-strand shortcut. The code reads the sign of each crossing as a letter of a two-strand braid word,
   closes that word with `braid_closure` and compares the diagram for equality. If it is the same
   diagram, the bracket comes from a polynomial recursion and no state is listed: with `u I + v E` for
   the smoothing sum (`E` squared is `delta E`), a positive crossing is `A I + A^-1 E` and a negative
   one swaps `A` and `A^-1`. Since `A^s + A^-s delta = -A^-3s`, each letter needs shifts and one
   subtraction. Closing `I` gives two circles and closing `E` gives one, so the result is
   `u * delta + v`.
3. Otherwise the code visits the `2^n` states. For each state it joins the labels with a union-find
   forest (the larger root is attached to the smaller root); the circle count starts at `2n` and falls
   by one for each join of two different classes. It counts the states in a table indexed by
   `(loops, #A)`.
4. It then adds, for each `loops` from 1 to the largest seen, the polynomial `delta^(loops-1)` (updated
   by one multiplication per step) times the count, shifted by the exponent `2 #A - n`.

**Range and errors.** 0 to 24 crossings. `Error::NoValue` when checked arithmetic overflows or a state
count or polynomial exceeds its storage. The cost is `2^n` states for a diagram that is not a canonical
two-strand closure.

**Source.** The state-sum model is Kauffman (1987) in the spec; it was not read, so the function stays in
the gap list. The shortcut of step 2 is a code fact, not a published result.

## jones_polynomial

**What.** The Jones polynomial in the variable `s = t^(1/2)`: the exponent `e` of the result is the power
`t^(e/2)`. A knot has only even `e`.

**Equation.** With `w` the writhe of the diagram (`crate::diagram::writhe`):

```text
V = (-A^3)^(-w) <D>,  then A^k -> s^(-k/2)
```

**Steps of the code.** Compute the bracket. For each non-zero coefficient at exponent `k0` of the bracket,
let `k = k0 - 3w` (the exponent of `A` in `V`). If `k` is odd the code returns `Error::NoValue`. The
coefficient goes to the exponent `-k/2` of `s`, with its sign changed when `w` is odd (the factor
`(-1)^w` of `(-A^3)^(-w)`). The lowest exponent of the result is `(3w - highest exponent of the bracket)/2`.

**Range and errors.** 0 to 24 crossings; the errors of `kauffman_bracket`, and `Error::NoValue` when an
exponent is odd or the result does not fit.

**Source.** The polynomial is Jones (1985), its state model is Kauffman (1987). Neither was read; the
function stays in the gap list.

## all_a_state_circles

**Definition.** The all-A state smooths every crossing `(a, b, c, d)` by joining `(a, b)` and `(c, d)`.
`all_a_state_circles` is the number of circles of that state. This is the state with `#A = n` in the
sum of `kauffman_bracket`.

**What the code does.** It makes a union-find forest on the labels `1..=2n` plus one more (size
`2 * 64 + 1`). The circle count starts at `edge_count()`. Each join of two different classes lowers it by
one. It returns the count, and at least 1 (so that a diagram with no crossing has 1 circle).

**Range.** Every valid `PdCode` (up to 64 crossings); no error.

## all_b_state_circles

**Definition.** The all-B state joins `(a, d)` and `(b, c)` at each crossing. `all_b_state_circles` is the
number of circles of that state, with the same count and the same lower limit 1 as `all_a_state_circles`.

**Range.** Every valid `PdCode`; no error.

## is_plus_adequate

**What.** True when, in the all-A state, at every crossing `(a, b, c, d)` the circle that holds `a`
differs from the circle that holds `c`.

**What the code does.** It builds the all-A forest as in `all_a_state_circles` and tests
`root(a) != root(c)` for all crossings. A diagram with no crossing is adequate.

**Source.** The notion of an adequate diagram is in Thistlethwaite (1988) and Lickorish (1997) in the
spec; neither was read, so the function stays in the gap list. Range: every valid `PdCode`; no error.

## is_minus_adequate

**What.** True when, in the all-B state, at every crossing `(a, b, c, d)` the circle that holds `a`
differs from the circle that holds `b`.

**What the code does.** It builds the all-B forest and tests `root(a) != root(b)` for all crossings.

**Source.** As `is_plus_adequate`; the function stays in the gap list. Range: every valid `PdCode`; no
error.
