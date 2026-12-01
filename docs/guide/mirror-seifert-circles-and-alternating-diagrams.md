# Mirror a diagram, count Seifert circles and test alternation

Compute the mirror image of a knot or link diagram, count Seifert circles after oriented smoothing, and test alternating under/over passes, with dimensionless counts and Boolean results.

## Inspect a closed braid and its mirror

Run this body in a function returning `Result<(), ricemath_knots::Error>`.

```rust
use ricemath_knots::{
    BraidWord, Error, PdCode, braid_closure, is_alternating, mirror, seifert_circle_count,
    writhe,
};
let word = BraidWord::new(2, &[1, 1, 1])?;
let knot = braid_closure(&word)?;
let image = mirror(&knot);
println!("Seifert circles: {}", seifert_circle_count(&knot));
assert_eq!(seifert_circle_count(&knot), word.strands());
assert_eq!(writhe(&image), -writhe(&knot));
assert_eq!(mirror(&image).crossings(), knot.crossings());
assert!(is_alternating(&knot));
assert!(is_alternating(&image));
let unknot = PdCode::unknot();
assert_eq!(seifert_circle_count(&unknot), 1);
assert!(is_alternating(&unknot));
assert_eq!(mirror(&unknot).crossings(), unknot.crossings());
Ok::<(), Error>(())
```

`mirror` changes every crossing and keeps edge labels and orientation. `seifert_circle_count` joins the oriented smoothing at every crossing and counts its circles. `is_alternating` checks that every edge has one under end and one over end.

## Check the inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `pd` | PD code, dimensionless | any validated diagram, at most 64 crossings | constructor returns `Error::InvalidInput` |

Use `PdCode::new` for a PD code or `braid_closure` for a braid word. Links with crossing-free components are not represented. The empty PD code represents one unknot.

## Handle errors

These three functions cannot fail on a validated `PdCode`; they return `PdCode`, `usize` and `bool`, respectively. The constructors and `braid_closure` return `Result`. Propagate their errors before inspecting the diagram.

## Accuracy

Results are exact. [The validation report](../validation-report.json) records, for each of `mirror`, `seifert_circle_count` and `is_alternating`: 72 rows, 66 exact route O matches and 6 error rows. Error rows include constructor rejections. No row is checked against an outside knot library. See [the specification](../../spec/moves.yaml).

The specification also records identities: mirroring twice restores the diagram, mirroring negates writhe, and a closed braid has as many Seifert circles as strands. Seifert, *Ueber das Geschlecht von Knoten* (1935), is a recorded reference with `read: none` and `locator: missing`.

## Avoid these pitfalls

- Alternation describes this diagram; it does not decide whether another diagram of the same link is alternating.
- Seifert circles need not be the original link components. Use `component_count` for those.
- Mirroring changes crossings; it does not reverse a component's orientation.
- Use `PdCode::switched` to change only one crossing.
- The unknot has one Seifert circle and is alternating.

## Related

- [Components, writhe and linking number](component-count-writhe-and-linking-number.md)
- [Kauffman bracket and Jones polynomial](kauffman-bracket-and-jones-polynomial.md)
- [Braid word problem and Dehornoy order](braid-word-problem-and-dehornoy-order.md)
- [Guide index](index.md)
