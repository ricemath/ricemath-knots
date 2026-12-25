# Methods of src/colorings.rs

The sources are in `docs/bibliography/functions.toml`. No source named here was read.

## fox_coloring_count

**What.** The number of Fox colorings of the diagram modulo the prime `p`, including the constant ones.
The unknot gives `p`.

**Derivation.** Start from the definition: a Fox `p`-coloring gives each arc a residue modulo `p` so
that at each crossing `2 a_over = a_under_in + a_under_out (mod p)`. Move every term to one side:
`2 a_over - a_under_in - a_under_out = 0`. These are linear homogeneous equations over the field
`GF(p)`, one for each crossing, in one unknown for each arc. Write them as `M x = 0` with `M` of one row
for each crossing and one column for each arc. The solutions of `M x = 0` form a vector space of
dimension `arcs - rank(M)`, so there are `p^(arcs - rank(M))` solutions. Each solution is a coloring.

**Steps of the code.**

1. `p` must be a prime below `2^16` (trial division; else `Error::InvalidInput`, argument `p`).
2. Arcs: an arc starts at each edge that is the `under_out` of a crossing and follows
   `PdCode::next_edge` up to the next such edge. A component with no under pass is one arc of its
   own. With no crossing the code takes the nullity 1.
3. `M` has `+2` in the column of the arc of `over_in` and `-1` (as `p - 1`) in the columns of the arcs of
   `under_in` and `under_out`; entries add when two roles use the same arc. It is stored in a fixed
   `[[u16; 128]; 64]` array.
4. The rank comes from Gauss-Jordan elimination modulo `p`: find the first row with a non-zero entry in
   the column, swap it up, scale it by the inverse `pivot^(p-2)` (Fermat), clear the column in all
   other rows. Products are formed in `u32`.
5. The result is `p^(arcs - rank)` by square-and-multiply in `u128`. An overflow is `Error::NoValue`.

**Range.** Diagrams up to 64 crossings.

## is_tricolorable

**Derivation.** A constant coloring `a` satisfies `2a = a + a` at every crossing, so the constant
colorings always solve the system of `fox_coloring_count` for `p = 3`; they form a space of dimension 1
(for a diagram with at least one arc). A tricoloring that uses more than one color is a solution that is
not constant. Such a solution exists exactly when the solution space has dimension of at least 2, that
is, `arcs - rank >= 2` over `GF(3)`.

**What the code does.** It builds the same matrix as `fox_coloring_count` for `p = 3` and returns
`arcs - rank >= 2`. The unknot code has the nullity 1 and gives false. It never computes `3^k`, so it
cannot overflow and returns no error.

## fox_coloring_count_mod

**What.** The number of Fox colorings modulo any `n` with `2 <= n < 2^16` (not only a prime).

**Steps of the code.**

1. `n` outside `2..2^16`: `Error::InvalidInput` (argument `n`).
2. Split `n` into prime powers `q = p^e` by trial division.
3. For each `q`, `kernel_exponent` finds the exponent `k` such that the colorings modulo `q` are `p^k`.
   It builds the matrix of `fox_coloring_count` modulo `q`. At each step it takes the entry with the
   lowest `p`-adic valuation `v` in the remaining block, swaps it to the pivot place (rows and columns),
   multiplies the row by the inverse of the unit part, clears the entries below it, and clears the rest
   of the pivot row by a column operation. It adds `v` to the total. At the end it adds
   `e * (arcs - number of pivots)`. A diagonal entry `p^v` allows `p^v` solutions and a free column allows
   `q`.
4. The count is the product of `p^k` over the prime powers, in checked `u128` arithmetic (an overflow is
   `Error::NoValue`).

**Source.** The unit and valuation steps are an elimination over `Z/q` that this section does not prove.
The function stays in the gap list.

## is_fox_colorable

**What.** True when the diagram has a Fox coloring modulo `n` that is not constant.

**Steps of the code.** Same input rule and same `kernel_exponent` as `fox_coloring_count_mod`. The
constant colorings give `p^e` solutions for the prime power `p^e`; the function returns true as soon as
one prime power of `n` has `k > e`. Otherwise it returns false. The error is the same as for
`fox_coloring_count_mod` (`Error::InvalidInput` for `n`).

**Source.** As `fox_coloring_count_mod`; the function stays in the gap list.
