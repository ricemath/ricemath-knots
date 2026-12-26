# Methods of src/moves.rs

The sources are in `docs/bibliography/functions.toml`. No source named here was read.

## mirror

**Definition.** The mirror image of a diagram changes every crossing: over becomes under.

**What the code does.** It applies `PdCode::switched` to each crossing in turn. The orientation does
not change; each sign flips. No error.

## seifert_circle_count

**What.** The number of Seifert circles of the oriented diagram: the circles that the oriented
smoothing of every crossing makes.

**Steps of the code.**

1. With no crossing the answer is 1.
2. Make a union-find on the labels `0..=2n`. At each crossing join `under_in` with `over_out` and
   `over_in` with `under_out`: these are the pairs that the oriented smoothing connects.
3. Count the labels `1..=2n` that are their own root.

**Range and errors.** Every valid `PdCode`, at most 64 crossings. No error.

**Source.** The construction (Seifert's algorithm) is from the cited paper; nobody read it for this row.

## is_alternating

**Definition.** A diagram is alternating when the crossings along each component are over, under, over,
under, and so on. Each edge joins two crossings, so this holds when each edge is an over end at one
crossing and an under end at the other.

**What the code does.** In each PD tuple `[a, b, c, d]` the places `a` and `c` are under ends and `b`
and `d` are over ends. It counts the under ends and over ends of each label. It returns `true` when
every label `1..=2n` has exactly one of each. The empty diagram gives `true`. No error.

## kink_count

**Definition.** A kink is a crossing with an edge that leaves the crossing and comes back to it: the
code tests `under_out == over_in` or `over_out == under_in`.

**What the code does.** It counts the crossings for which the test is true. No error.

## remove_kinks

**What.** The diagram with the kinks removed, and the number of circles that were dropped.

**Steps of the code.**

1. While a kink exists (the first one, by crossing index), smooth it with `PdCode::smoothed`.
2. The loop that the smoothing cuts off is not counted: the code adds `extra - 1` (not below 0) to the
   count of circles, where `extra` is the circle count that `smoothed` gives. For a diagram that ends
   with no crossing, `smoothed` already gives one less.
3. Return the diagram and the count.

**Range and errors.** Errors of `PdCode::smoothed` and `PdCode::from_oriented`. The row has no source
for the claim that the result has the same link type; the code is the first Reidemeister move.
