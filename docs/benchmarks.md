# Benchmarks and batch calls

## Choice of batch functions

No function of this library gets a batch call. The set of chosen functions is empty.

## Reason

A batch call is for a plain `f64` function that a user calls for each row of a table. This library has none.
Every public function works on an exact discrete object and gives an exact result:

- the inputs are a planar diagram code (`PdCode`) or a braid word (`BraidWord`), that is lists of whole numbers;
- the results are Laurent polynomials with integer coefficients, whole numbers, or Fox colorings;
- the crate has no `f64` result, and `f64` only appears at the edge of the number forms
  (see `docs/number-forms.tsv`), where a whole number or a ratio is refused or rounded one time.

A function takes a whole diagram, not one number for each row, so a loop over a table of numbers does not exist.
The work of a function is a whole-array algorithm (state sums, Burau matrices, ordering of braid words,
elimination) with data-dependent branches and checked integer arithmetic. No batch call is written, and
`src/batch.rs` and `tests/batch.rs` are not made.

## SIMD decision

| Function group | SIMD candidate | Reason |
| --- | --- | --- |
| Kauffman bracket, Jones, Alexander, Conway, HOMFLY-PT | no | exact integer polynomial algebra with checked overflow and branches; no fixed `f64` sequence |
| Fox colorings | no | linear algebra over whole numbers with data-dependent pivots |
| Dehornoy order, braid moves | no | rewriting of a word of whole numbers; the next step depends on the last |
| Number forms (`to_f64`) | no | one conversion for each call; not a hot path |

No speed is written here: this run measured none, and no SIMD kernel is part of this task.
