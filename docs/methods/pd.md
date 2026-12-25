# Methods of src/pd.rs

The sources are in `docs/bibliography/functions.toml`. No source named here was read. A `PdCode` holds
at most `MAX_CROSSINGS = 64` crossings as PD tuples `[a, b, c, d]` of edge labels `1..=2n`, a bit set of
positive crossings and a bit set of the labels where a component starts. Each component has consecutive
labels along its direction.

## Roles::tuple

**Definition.** The PD tuple of one oriented crossing. A positive crossing is
`[under_in, over_out, under_out, over_in]`; a negative one is `[under_in, over_in, under_out, over_out]`.
The code picks one of the two arrays by the field `positive` and does not check the labels. No error.

## Roles::switched

**Definition.** The crossing with the over and under strands exchanged: `under_in` takes the value of
`over_in`, `under_out` of `over_out`, `over_in` of `under_in`, `over_out` of `under_out`, and `positive`
flips. No error.

## PdCode::unknot

**Definition.** The diagram with no crossing, which stands for one unknot. All fields are zero. A
`const fn`; no error. `PdCode::default()` gives the same value.

## PdCode::new

**What.** Checks a list of PD tuples and finds the orientation and the crossing signs.

**Steps of the code.**

1. More than 64 crossings is an error. Each label must be in `1..=2n` and appear exactly twice (else
   `Error::InvalidInput`, argument `crossings`).
2. Planarity: from the four places of each tuple the code makes a rotation system (next place counter
   clockwise at the same crossing) and counts its faces `F`. It counts the connected pieces `k` with a
   union-find on the crossings joined by an edge. The diagram is accepted when `F = n + 2k`. This is
   Euler's formula for `k` spherical pieces with `n` vertices and `2n` edges; the row does not derive it.
   The empty list is accepted.
3. Orientation: for each component, starting at the least label that has no direction yet, the code tries
   the two ways to leave the start edge. A way is valid when the labels grow by 1 along it and each
   crossing is entered at the place that the under pass requires (an under pass goes from place `a` to
   place `c`). The component must have exactly one valid way; none, or both, is an error. A component of
   one edge is an error.
4. The sign of a crossing is positive when the edge at place `d` is directed into the crossing.

**Range and errors.** `Error::InvalidInput` (argument `crossings`) for each refusal above. A component of
two edges with no under pass has no defined direction and is refused.

## PdCode::from_oriented

**What.** Makes a diagram from crossings given by roles, with arbitrary nonzero edge ids.

**Steps of the code.**

1. At most 64 crossings. Each crossing gives two successors: `under_in -> under_out` and
   `over_in -> over_out`. Each id must be nonzero, appear once as an incoming and once as an outgoing
   end (else `Error::InvalidInput`, argument `roles`).
2. Relabel: follow each cycle of successors and number its ids `1, 2, 3, ...` in order, cycle after cycle;
   the first label of each cycle is a component start.
3. Write each crossing as the tuple of its relabelled roles, with the sign as given.
4. Run the planarity test of `PdCode::new`; a failure is `Error::InvalidInput` (argument `roles`).

**Range and errors.** As written. The signs are not checked against the geometry.

## PdCode accessors

**Definition.** `crossings()` is the slice of the stored tuples. `crossing_count()` is the number of
crossings `n`. `edge_count()` is `2n`. `component_count()` is 1 for a diagram with no crossing and else
the number of component starts. They read the stored fields; no error.

## PdCode::component_of

**Definition.** The index of the component that holds an edge, counting the components in the order of
their start labels from 0. `None` for the label 0 or a label above `2n`. The code counts the component
starts at or below the label and subtracts 1.

## PdCode::next_edge

**Definition.** The edge after `edge` along the orientation. It is `edge + 1`, except at the last edge of
a component, where it is the first edge of the same component. `None` for the label 0 or above `2n`.

## PdCode::roles

**Definition.** The `Roles` of crossing `x`. With the tuple `[a, b, c, d]`: `under_in = a`,
`under_out = c`; for a positive crossing `over_in = d` and `over_out = b`; for a negative one
`over_in = b` and `over_out = d`. `None` when `x` is not below the crossing count.

## PdCode::sign

**Definition.** `+1` when `roles(x)` is positive, `-1` when it is negative, `None` when `x` is not below
the crossing count.

## PdCode::switched

**Definition.** The diagram with crossing `x` changed from over to under: its tuple is replaced by the
tuple of `Roles::switched` and its sign bit flips. The labels and the other crossings do not change.
`Error::InvalidInput` (argument `crossing`) when `x` is not below the crossing count.

## PdCode::smoothed

**What.** The oriented smoothing of crossing `x`, with the number of circles that it makes.

**Steps of the code.**

1. Get the roles of `x` (else `Error::InvalidInput`, argument `crossing`). Collect the roles of the other
   crossings.
2. The smoothing joins `under_in` to `over_out` and `over_in` to `under_out`. If `under_in = over_out`
   this join is a closed loop: count one loop. Else rename `over_out` to `under_in` in the other crossings
   (and in the held `over_in` and `under_out`).
3. Likewise for the second join: if the held `over_in` equals the held `under_out` count one loop; else
   rename `under_out` to `over_in`.
4. If no crossing is left, return the unknot and `loops - 1` (not below 0). Else return
   `PdCode::from_oriented` of the rest, with `loops`.

**Range and errors.** `Error::InvalidInput` for a bad index. The errors of `from_oriented` can appear in
principle. The signs of the other crossings are unchanged.
