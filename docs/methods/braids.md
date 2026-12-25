# Methods of src/braids.rs

The sources are in `docs/bibliography/functions.toml`. No source named here was read.

## braid_closure

**What.** The closure of a braid word, with the strands joined from the top to the bottom, as a `PdCode`.

**Steps of the code.**

1. Mark the strand positions `i - 1` and `i` for each letter `+-i`. If one of the `n` positions is not
   marked, return `Error::InvalidInput` (`b`): every strand must take part in a letter.
2. Give the positions the first labels `1..=n`. Keep the current label of each position (`cur`) and a
   counter of fresh labels that starts at `n + 1`.
3. For each letter `+-i` read the incoming labels `a_in = cur[i-1]` and `b_in = cur[i]` and make two fresh
   labels `a_out` and `b_out`. Set `cur[i] = a_out` and `cur[i-1] = b_out` (the two strands change
   places). A positive letter gives the crossing with `over_in = a_in`, `over_out = a_out`,
   `under_in = b_in`, `under_out = b_out`. A negative letter swaps the roles of the two strands:
   `over` is the strand `b`, `under` is the strand `a`.
4. Close the strands: each label that is the last label of a position is replaced by the first label of
   the same position in the `out` fields of all crossings.
5. Build the diagram with `PdCode::from_oriented`, which checks the labels and the planarity and may
   return an error.

**Range and errors.** At most 16 strands and 64 letters (the limits of `BraidWord`). The result has as
many crossings as the word has letters.

**Source.** The closure of a braid is in the books cited by the spec (Birman; Artin 1925 for the group).
The orientation rule of the labels is a rule of this crate (see the `PdCode` docs). Nothing was read, so
the function stays in the gap list.

## exponent_sum

**Definition.** The exponent sum of a braid word is the number of positive letters minus the number of
negative letters. It is the writhe of the closure of the word. This section takes the first sentence as
the definition.

**What the code does.** It adds `signum` of each letter (+1 or -1) as `i32`. The empty word gives 0. There
is no error; the sum of at most 64 terms cannot overflow.
