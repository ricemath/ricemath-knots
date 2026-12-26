# Methods of src/diagram.rs

The sources are in `docs/bibliography/functions.toml`. No source named here was read.

## component_count

**Definition.** The number of components of the link of the diagram. The function calls
`PdCode::component_count`, which gives 1 for a diagram with no crossing (the unknot) and else the
number of components found when the diagram was made. No error.

## writhe

**Definition.** The writhe of an oriented diagram is the sum of the signs of its crossings, each
`+1` or `-1`.

**What the code does.** It adds `PdCode::sign(x)` for each crossing `x` from 0 to the crossing count.
The sum is an `i32`; 64 crossings at most, so it cannot overflow. The empty diagram gives 0. No error.

## linking_number

**Definition.** For two different components `i` and `j` of an oriented link, the linking number is
half the sum of the signs of the crossings where one strand is from `i` and the other from `j`.

**What the code does.**

1. `i` must be below the component count (else `Error::InvalidInput`, argument `i`). `j` must be below
   it and differ from `i` (else argument `j`).
2. For each crossing, find the components of its `under_in` and `over_in` edges. When they are
   `(i, j)` or `(j, i)`, add `+1` for a positive crossing and `-1` for a negative one.
3. Return the sum divided by 2 (integer division).

The sum is even for a link (each pair of components crosses an even number of times); the code does
not test that.
