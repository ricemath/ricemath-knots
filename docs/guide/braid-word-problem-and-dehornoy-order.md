# Solve the braid word problem and compare braids in the Dehornoy order

Decide whether two braid words are the same element of the braid group (the word problem), whether a braid is trivial and which is larger in the Dehornoy order, by Dehornoy handle reduction. Also form the braid closure as a knot or link diagram.

## Compare braid words and close a braid

```rust
use ricemath_knots::{
    BraidWord, Error, braid_closure, braids_equal, exponent_sum, handle_reduce,
    is_trivial_braid, sigma_compare, writhe,
};
// +i is the Artin generator sigma_i; -i is its inverse.
let a = BraidWord::new(3, &[1, 2, 1])?;
let b = BraidWord::new(3, &[2, 1, 2])?;
let reduced = handle_reduce(&BraidWord::new(3, &[1, 2, -1])?)?;
println!(
    "equal {}, order {:?}",
    braids_equal(&a, &b)?,
    sigma_compare(&a, &b)?
);
println!("reduced {:?}", reduced.letters());
assert!(braids_equal(&a, &b)?);
assert_eq!(reduced.letters(), &[-2, 1, 2]);
assert!(!is_trivial_braid(&a)?);
let empty = BraidWord::new(3, &[])?;
assert_eq!(sigma_compare(&empty, &a)?, core::cmp::Ordering::Less);
let closure = braid_closure(&a)?;
println!("exponent sum {}", exponent_sum(&a));
assert_eq!(writhe(&closure), exponent_sum(&a));
Ok::<(), Error>(())
```

## Check the inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `strands` | count | `2..=16` | `Error::InvalidInput` (`strands`) |
| `letters`, length | count | at most 64 | `Error::InvalidInput` (`letters`) |
| each letter | signed generator index | `1 <= abs(letter) < strands` | `Error::InvalidInput` (`letters`) |
| `a`, `b` of a comparison | strands | equal counts | `Error::InvalidInput` (`b`) |
| word given to `braid_closure` | strand positions | every position takes part in a letter | `Error::InvalidInput` (`b`) |

## Handle errors

`Error::NoValue` means the work word passed 4096 letters (`MAX_WORK_LETTERS`), or the result of `handle_reduce` has more than 64 letters. `exponent_sum` cannot fail on a valid `BraidWord`.

## Accuracy

Results are exact. [The validation report](../validation-report.json) records exact matches with Python definitions:

| Function | Rows | Exact matches | Error rows |
|---|---|---|---|
| `handle_reduce` | 61 | 59 | 2 |
| `is_trivial_braid` | 61 | 60 | 1 |
| `braids_equal`, `sigma_compare` (each) | 59 | 37 | 22 |
| `braid_closure` | 69 | 61 | 8 |
| `exponent_sum` | 69 | 64 | 5 |

See the [reduction](../../spec/dehornoy.yaml) and [closure](../../spec/braids.yaml) specifications. The method is that of Dehornoy, *A fast method for comparing braids* (1997), not read for the implementation.

## Avoid these pitfalls

- A reduced word is not a canonical form: compare braids with `braids_equal`, not by letters.
- `BraidWord::is_empty` checks stored length; `is_trivial_braid` checks the group element.
- `Less` means `a < b`.
- `braid_closure` rejects the empty word.

## Related

- [Components, writhe and linking number](component-count-writhe-and-linking-number.md)
- [Kauffman bracket and Jones polynomial](kauffman-bracket-and-jones-polynomial.md)
