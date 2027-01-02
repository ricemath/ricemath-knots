# ricemath-knots

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-knots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-knots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-knots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-knots/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-knots/blob/main/blood/README.md)
## In plain words

This library tells you facts about [knots](https://en.wikipedia.org/wiki/Knot_theory) and [braids](https://en.wikipedia.org/wiki/Braid_group). You give it a flat drawing of a knot as a list of crossings, and it gives back exact whole numbers and [polynomials](https://en.wikipedia.org/wiki/Polynomial) that tell one knot from another.

**What you can do with it:**

Each function `name` uses the input types shown in its signature. For functions with real inputs, `name` takes `f64`, `name_f32` takes `f32` and rounds the result one time, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. The ratio result is exact when the function is a formula made from addition, subtraction, multiplication, division and whole powers. A 64-bit integer that `f64` cannot hold exactly is an error. The complete list is in `docs/number-forms.tsv`.

- Count the separate loops of a drawing and its twist: [component_count](#component_count), [writhe](#writhe) and [linking_number](#linking_number).
- Turn a braid into the drawing of its closed loop with [braid_closure](#braid_closure), then ask the questions below about it.
- Tell two knots apart with a knot [invariant](https://en.wikipedia.org/wiki/Knot_invariant): [alexander_polynomial](#alexander_polynomial), [jones_polynomial](#jones_polynomial), [homfly_polynomial](#homfly_polynomial) or [knot_determinant](#knot_determinant).
- Prove that a loop is really knotted, with the colouring tests [is_tricolorable](#is_tricolorable) and [fox_coloring_count](#fox_coloring_count).
- Check if two <abbr title="A list of numbers. Each number says which two neighbouring strands cross, and in which way.">braid words</abbr> give the same braid, and sort braids: [braids_equal](#braids_equal), [handle_reduce](#handle_reduce) and [sigma_compare](#sigma_compare).
- Make a drawing simpler or flip it: [remove_kinks](#remove_kinks) and [mirror](#mirror).
- Find the least number of strands that a braid for the knot needs: [braid_index_lower_bound](#braid_index_lower_bound).

**Who uses it:**

- Students and researchers in [knot theory](https://en.wikipedia.org/wiki/Knot_theory) who want exact numbers to check a calculation or a conjecture.
- Scientists who study [knotted molecules](https://en.wikipedia.org/wiki/Molecular_knot), such as loops of DNA: they describe a loop by its drawing and test if it is knotted.
- Software authors who need a small, exact knot tool for a program. The library has no dependency, makes no memory allocation and works without the Rust standard library.
- Teachers who want a worked trefoil, figure-eight or Hopf link example with true numbers.

**Main topics:**

- [Knot theory](https://en.wikipedia.org/wiki/Knot_theory): the study of closed loops of string in space, and of how to tell two loops apart.
- [Links](https://en.wikipedia.org/wiki/Link_%28knot_theory%29): several loops that may be tangled together. The Hopf link is the simplest.
- [Knot invariants](https://en.wikipedia.org/wiki/Knot_invariant): numbers or formulas that stay the same when you move the string without a cut.
- [Alexander polynomial](https://en.wikipedia.org/wiki/Alexander_polynomial) and Conway polynomial: the oldest knot polynomial, and the same formula in another letter.
- [Jones polynomial](https://en.wikipedia.org/wiki/Jones_polynomial) and [Kauffman bracket](https://en.wikipedia.org/wiki/Bracket_polynomial): a polynomial from a sum over all ways to cut each crossing.
- [HOMFLY-PT polynomial](https://en.wikipedia.org/wiki/HOMFLY_polynomial): a polynomial in two letters that holds more than the two above.
- [Braid groups](https://en.wikipedia.org/wiki/Braid_group): strands that go up and cross, with the [Dehornoy order](https://en.wikipedia.org/wiki/Dehornoy_order) and the [Burau representation](https://en.wikipedia.org/wiki/Burau_representation).
- [Fox colourings](https://en.wikipedia.org/wiki/Fox_n-coloring): numbers on the arcs of a drawing that obey one rule at each crossing.
- [Seifert circles](https://en.wikipedia.org/wiki/Seifert_surface) and the [writhe](https://en.wikipedia.org/wiki/Writhe): what you read from the direction and the signs of the crossings.
- [Reidemeister moves](https://en.wikipedia.org/wiki/Reidemeister_move) and [alternating knots](https://en.wikipedia.org/wiki/Alternating_knot): the moves that change a drawing and not the knot, and the knots with an over-under-over-under drawing.

**A small example.** The list of crossings `[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]` is a drawing of a trefoil (the simplest knot, with three crossings). For this drawing the library gives:

- `writhe`: 3.
- `knot_determinant`: 3.
- `alexander_polynomial`: `t^-1 - 1 + t`, stored as the coefficients 1, -1, 1.

The plain loop (the unknot) has Alexander polynomial 1. So this loop is knotted.

## Install

### Ada

The library is not on the Alire index yet. Read the [Ada page](docs/ada.md) for the steps from the source.

### Perl

Install the module from CPAN with `cpanm Math::RiceMath::Knots`. Read the [Perl install guide](docs/perl.md).

### Rust

Run this command in your project:

```sh
cargo add ricemath-knots
```

Or add this line to the `[dependencies]` table of your `Cargo.toml`:

```toml
ricemath-knots = "0.1"
```

- Requires Rust 1.85 or later (edition 2024).
- Versions on crates.io: 0.1.0 and 0.1.1 (both 2026-12-08) and 0.1.2 (2026-12-14).
- The crate works on every platform that Rust supports. It also works with `no_std`: set `default-features = false` on the dependency.
- The default `std` feature is empty.

**Worked examples:** see [worked examples](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/examples.md) for braid, link and knot calculations.

Import what you need with a `use` line:

```rust,ignore
use ricemath_knots::{
    BraidWord, PdCode, braid_closure, jones_polynomial,
};
```

## Quick start

This program makes the trefoil (the simplest knot) from a braid word and prints three facts about it:

```rust
use ricemath_knots::{
    BraidWord, Error, braid_closure, component_count,
    jones_polynomial, writhe,
};
fn main() -> Result<(), Error> {
    let word = BraidWord::new(2, &[1, 1, 1])?;
    let knot = braid_closure(&word)?;
    let jones = jones_polynomial(&knot)?;
    println!("components: {}", component_count(&knot));
    println!("writhe: {}", writhe(&knot));
    println!("Jones coefficients: {:?}", jones.coefficients());
    println!("lowest power of s: {:?}", jones.low_exponent());
    Ok(())
}
```

```text
components: 1
writhe: 3
Jones coefficients: [1, 0, 0, 0, 1, 0, -1]
lowest power of s: Some(2)
```

This program shows an error. A braid word with 2 strands cannot have the letter 3:

```rust
use ricemath_knots::BraidWord;
fn main() {
    // Letter 3 does not exist for 2 strands.
    match BraidWord::new(2, &[1, 3]) {
        Ok(word) => println!("word with {} letters", word.len()),
        Err(error) => println!("error: {error}"),
    }
}
```

```text
error: invalid input letters: each letter is +-1 ..= +-(strands - 1)
```

Read a coefficient with `jones.coefficient(e)`. The exponent `e` is the power of `s`, where `s = t^(1/2)`.

## Functions

The [bibliography](https://github.com/ricemath/ricemath-knots/blob/main/docs/pages/bibliography.md) names the source of each function.

A knot is one closed loop. A link can have several loops. A component is one loop of a link.
A diagram is a flat drawing that marks which strand goes over at each crossing.
A polynomial is a sum of powers of a variable. A coefficient is the whole number in front of a power.
A smoothing cuts and reconnects a crossing so that its two strands no longer cross.
A prime is a whole number above 1 with no divisors other than 1 and itself.
Modulo `n` means that numbers repeat from 0 to `n - 1`.

The table is the index. Each name links to its section. All numbers are dimensionless: there are no physical units.

| Function | What it does |
|---|---|
| [`component_count`](#component_count) | Tells you how many separate loops the diagram has. |
| [`writhe`](#writhe) | Tells you the sum of the signs of all crossings. |
| [`linking_number`](#linking_number) | Tells you how many times two loops of a link wind around each other. |
| [`seifert_circle_count`](#seifert_circle_count) | Tells you how many circles you get when you smooth every crossing along the direction of the string. |
| [`braid_closure`](#braid_closure) | Turns a braid into the diagram of its closed loop. |
| [`exponent_sum`](#exponent_sum) | Tells you the number of positive letters minus the number of negative letters of a braid word. |
| [`handle_reduce`](#handle_reduce) | Makes a braid word shorter without a change of the braid. |
| [`is_trivial_braid`](#is_trivial_braid) | Tells you if a braid does nothing, so that it is the same as no crossings at all. |
| [`braids_equal`](#braids_equal) | Tells you if two braid words give the same braid, even when they look different. |
| [`sigma_compare`](#sigma_compare) | Tells you which of two braids is smaller in the Dehornoy order. |
| [`burau_matrix`](#burau_matrix) | Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. |
| [`alexander_polynomial`](#alexander_polynomial) | Gives you the Alexander polynomial, a formula that is the same for the same knot. |
| [`conway_polynomial`](#conway_polynomial) | Gives you the Conway polynomial, the same knot formula in another letter. |
| [`knot_determinant`](#knot_determinant) | Gives you one whole number of a knot. |
| [`arf_invariant`](#arf_invariant) | Tells you the Arf invariant of a knot: 0 or 1. |
| [`kauffman_bracket`](#kauffman_bracket) | Gives you the Kauffman bracket, a raw formula that you make from the diagram. |
| [`jones_polynomial`](#jones_polynomial) | Gives you the Jones polynomial, a well known knot formula. |
| [`homfly_polynomial`](#homfly_polynomial) | Gives you the HOMFLY-PT polynomial, a formula with two letters. |
| [`braid_index_lower_bound`](#braid_index_lower_bound) | Tells you the least number of strands that a braid needs to make this knot. |
| [`is_alternating`](#is_alternating) | Tells you if the string goes over, under, over, under all along each loop. |
| [`kink_count`](#kink_count) | Tells you how many small twists a diagram has. |
| [`remove_kinks`](#remove_kinks) | Removes all small twists from a diagram. |
| [`mirror`](#mirror) | Gives you the mirror image of a diagram. |
| [`is_plus_adequate`](#is_plus_adequate) | Tells you if a diagram passes the plus adequacy test. |
| [`is_minus_adequate`](#is_minus_adequate) | Tells you if a diagram passes the minus adequacy test. |
| [`all_a_state_circles`](#all_a_state_circles) | Tells you how many circles you get when you smooth every crossing the A way. |
| [`all_b_state_circles`](#all_b_state_circles) | Tells you how many circles you get when you smooth every crossing the B way. |
| [`fox_coloring_count`](#fox_coloring_count) | Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. |
| [`fox_coloring_count_mod`](#fox_coloring_count_mod) | Tells you the same count for any modulus, not only a prime. |
| [`is_fox_colorable`](#is_fox_colorable) | Tells you if a diagram has a colouring with at least two different colours modulo `n`. |
| [`is_tricolorable`](#is_tricolorable) | Tells you if a diagram can be coloured with three colours and at least two different colours. |

Task guides are in the [guide index](https://github.com/ricemath/ricemath-knots/blob/main/docs/guide/index.md).

A function that can fail returns `Result<T, Error>`. Several functions take a `PdCode` or a `BraidWord`. Read these two types first.

### `component_count`

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Call:**

```rust,ignore
pub fn component_count(pd: &PdCode) -> usize
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

`PdCode` means planar diagram code: a checked list of crossings in a flat drawing.
Its fields are private. Use these methods to build and read it:

- `PdCode::new(crossings: &[[u8; 4]]) -> Result<PdCode, Error>` accepts at most 64 crossings (`MAX_CROSSINGS`).
- A crossing `[a, b, c, d]` lists edges counterclockwise from the incoming under edge `a`. The outgoing under edge is `c`. An edge label identifies a piece of string between crossings.
- Each label in `1..=2n` occurs two times, where `n` is the crossing count. Labels grow consecutively along each component (one loop). They set the direction of travel and the crossing signs.
- The constructor checks that the diagram is planar and has a defined direction on each loop. Invalid labels, a nonplanar code or an undefined direction give `Error::InvalidInput { name: "crossings", reason }`. Correct the crossing list.
- `PdCode::from_oriented(roles: &[Roles]) -> Result<PdCode, Error>` accepts explicit directions. Invalid roles give `Error::InvalidInput { name: "roles", reason }`. Correct the labels and directions.
- `Roles` has five public fields. `under_in`, `under_out`, `over_in` and `over_out` are `u8` edge labels. `positive` is a `bool`: `true` for a positive crossing. All fields have no unit.
- `PdCode::unknot()` has no crossings. It represents one plain loop. The crate does not represent links with crossing-free components.
- `crossings()` reads the crossing list. `crossing_count()` reads its length. `roles(i)` and `sign(i)` read a crossing's directions and sign. They return `None` if `i` is outside the list.


**Result:** `usize`, no unit. The number of loops.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, component_count};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", component_count(&trefoil));
```

```text
1
```

**Method:** It follows each loop from edge to edge and counts the loops.

### `writhe`

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Call:**

```rust,ignore
pub fn writhe(pd: &PdCode) -> i32
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `i32`, no unit. The sum of the crossing signs.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, writhe};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", writhe(&trefoil));
```

```text
3
```

**Method:** It adds the sign of each crossing.

### `linking_number`

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Call:**

```rust,ignore
pub fn linking_number(
    pd: &PdCode,
    i: usize,
    j: usize,
) -> Result<i32, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.
- `i`: type `usize`; unit none. Index of the first loop, from 0. Limits: Below the loop count; not equal to `j`.
- `j`: type `usize`; unit none. Index of the second loop, from 0. Limits: Below the loop count; not equal to `i`.

**Result:** `i32`, no unit. Half the sum of the signs of the crossings between loop `i` and loop `j`.

**Errors:** `Error::InvalidInput`: `i` or `j` is outside the loop count, or they are equal. Use two different indices below `component_count(pd)`. The error fields `name` and `reason` are static strings. `name` identifies the input. `reason` explains the fault. See [Errors](#errors) for the enum and its other variant.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, linking_number};
let hopf = braid_closure(&BraidWord::new(2, &[1, 1])?)?;
println!("{}", linking_number(&hopf, 0, 1)?);
```

```text
1
```

**Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

### `seifert_circle_count`

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Call:**

```rust,ignore
pub fn seifert_circle_count(pd: &PdCode) -> usize
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `usize`, no unit. The number of circles after smoothing in the direction of travel. The genus counts handles of a surface bounded by the knot. The braid index is the fewest strands in any braid whose closure gives the link.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, seifert_circle_count};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", seifert_circle_count(&trefoil));
```

```text
2
```

**Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

### `braid_closure`

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Call:**

```rust,ignore
pub fn braid_closure(b: &BraidWord) -> Result<PdCode, Error>
```

**Inputs:**

- `b`: type `&BraidWord`; unit none. A checked braid word. Limits: 2 to 16 strands, 0 to 64 letters.

A braid is a set of strands that cross as they go up. A braid word lists those crossings.
`BraidWord` has private fields. Build it with
`BraidWord::new(strands: usize, letters: &[i8]) -> Result<BraidWord, Error>`.
It accepts 2 to 16 strands (`MAX_STRANDS`) and at most 64 letters (`MAX_LETTERS`).
A letter is `+i` or `-i`, with `1 <= i < strands`.
The letter `+i` puts the strand at position `i` over its neighbour at position `i + 1`.
The letter `-i` gives the inverse crossing.
An invalid strand count gives `Error::InvalidInput { name: "strands", reason }`.
An invalid letter or too many letters gives `Error::InvalidInput { name: "letters", reason }`.
Correct the count or the letters. Read the fields with `strands()`, `letters()` and `len()`.
All counts and letters have no unit.


**Result:** `PdCode`, no unit. The oriented closure.

**Errors:** `Error::InvalidInput`: a strand position takes part in no letter, or the closure has no valid planar diagram code with a defined direction. Use a word that touches every strand position and gives a supported diagram. Crossing-free components cannot be represented.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure};
let word = BraidWord::new(2, &[1, 1, 1])?;
let knot = braid_closure(&word)?;
println!("{} crossings", knot.crossing_count());
```

```text
3 crossings
```

**Method:** It joins the top of each strand to its bottom and numbers the edges.

### `exponent_sum`

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Call:**

```rust,ignore
pub fn exponent_sum(b: &BraidWord) -> i32
```

**Inputs:**

- `b`: type `&BraidWord`; unit none. A checked braid word. Limits: 2 to 16 strands, 0 to 64 letters.

**Result:** `i32`, no unit. Positive letters minus negative letters.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, exponent_sum};
let word = BraidWord::new(3, &[1, 2, -1, 1])?;
println!("{}", exponent_sum(&word));
```

```text
2
```

**Method:** It counts the letters by sign.

### `handle_reduce`

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Call:**

```rust,ignore
pub fn handle_reduce(b: &BraidWord) -> Result<BraidWord, Error>
```

**Inputs:**

- `b`: type `&BraidWord`; unit none. A checked braid word. Limits: 2 to 16 strands, 0 to 64 letters.

**Result:** `BraidWord`, no unit. The handle-reduced word, with the same strand count.

**Errors:** `Error::NoValue`: the work needs more than 4096 letters, or the result needs more than 64 letters. Try a shorter word for the same braid.

**Example:**

```rust
use ricemath_knots::{BraidWord, handle_reduce};
let word = BraidWord::new(3, &[1, 2, -1])?;
let reduced = handle_reduce(&word)?;
println!("{:?}", reduced.letters());
```

```text
[-2, 1, 2]
```

**Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

### `is_trivial_braid`

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Call:**

```rust,ignore
pub fn is_trivial_braid(b: &BraidWord) -> Result<bool, Error>
```

**Inputs:**

- `b`: type `&BraidWord`; unit none. A checked braid word. Limits: 2 to 16 strands, 0 to 64 letters.

**Result:** `bool`, no unit. `true` when the braid is the identity.

**Errors:** `Error::NoValue`: the work needs more than 4096 letters. Try a shorter word for the same braid.

**Example:**

```rust
use ricemath_knots::{BraidWord, is_trivial_braid};
let word = BraidWord::new(2, &[1, -1])?;
println!("{}", is_trivial_braid(&word)?);
```

```text
true
```

**Method:** It reduces the word by handle reduction and tests whether no letters stay.

### `braids_equal`

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Call:**

```rust,ignore
pub fn braids_equal(a: &BraidWord, b: &BraidWord) -> Result<bool, Error>
```

**Inputs:**

- `a`: type `&BraidWord`; unit none. A checked braid word. Limits: 2 to 16 strands, 0 to 64 letters.
- `b`: type `&BraidWord`; unit none. A checked braid word. Limits: 2 to 16 strands, 0 to 64 letters.

**Result:** `bool`, no unit. `true` when the two braids are equal.

**Errors:** `Error::InvalidInput`: the strand counts differ. Use words with the same strand count. `Error::NoValue`: reduction needs more than 4096 letters. Try shorter words for the same braids.

**Example:**

```rust
use ricemath_knots::{BraidWord, braids_equal};
let a = BraidWord::new(3, &[1, 2, 1])?;
let b = BraidWord::new(3, &[2, 1, 2])?;
println!("{}", braids_equal(&a, &b)?);
```

```text
true
```

**Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

### `sigma_compare`

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Call:**

```rust,ignore
pub fn sigma_compare(
    a: &BraidWord,
    b: &BraidWord,
) -> Result<Ordering, Error>
```

**Inputs:**

- `a`: type `&BraidWord`; unit none. A checked braid word. Limits: 2 to 16 strands, 0 to 64 letters.
- `b`: type `&BraidWord`; unit none. A checked braid word. Limits: 2 to 16 strands, 0 to 64 letters.

**Result:** `core::cmp::Ordering`, no unit: `Less`, `Equal` or `Greater`. These compare `a` with `b` in the Dehornoy order, a total order of braids with the same strand count.

**Errors:** `Error::InvalidInput`: the strand counts differ. Use words with the same strand count. `Error::NoValue`: reduction needs more than 4096 letters. Try shorter words for the same braids.

**Example:**

```rust
use ricemath_knots::{BraidWord, sigma_compare};
let a = BraidWord::new(3, &[1, 2])?;
let b = BraidWord::new(3, &[2, 1])?;
println!("{:?}", sigma_compare(&a, &b)?);
```

```text
Less
```

**Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

### `burau_matrix`

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Call:**

```rust,ignore
pub fn burau_matrix(
    b: &BraidWord,
    out: &mut [LaurentPoly],
) -> Result<usize, Error>
```

**Inputs:**

- `b`: type `&BraidWord`; unit none. A checked braid word. Limits: 2 to 16 strands, 0 to 64 letters.
- `out`: type `&mut [LaurentPoly]`; unit none. Buffer for the matrix, row by row. Limits: At least strands times strands entries.

**Result:** `usize`, no unit. The count of entries written to `out`.
The first `b.strands() * b.strands()` entries hold the matrix in row order.
Entries after that range stay unchanged on success. If the function fails, discard the buffer contents.

`LaurentPoly` is a polynomial that can have negative powers. Its fields are private.
It stores `i64` coefficients (the whole numbers in front of each power).
It holds a span of at most 128 coefficients, including zeros between nonzero coefficients.
`coefficients()` reads that span, from the lowest to the highest power.
`low_exponent()` and `high_exponent()` return `Option<i32>`; both return `None` for zero.
`coefficient(e)` reads the coefficient at power `e`, or zero outside the span.
Coefficients and powers have no unit. The Burau matrix uses the variable `t`.


**Errors:** `Error::InvalidInput`: `out` is too short. Provide at least `b.strands() * b.strands()` entries. `Error::NoValue`: a coefficient or a polynomial exceeds its storage limit. Try a shorter word for the same braid.

**Example:**

```rust
use ricemath_knots::{BraidWord, LaurentPoly, burau_matrix};
let word = BraidWord::new(2, &[1])?;
let mut out = [const { LaurentPoly::zero() }; 4];
println!("{} entries", burau_matrix(&word, &mut out)?);
```

```text
4 entries
```

**Method:** It multiplies one small matrix for each letter.

### `alexander_polynomial`

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Call:**

```rust,ignore
pub fn alexander_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: One loop only, 0 to 20 crossings.

**Result:** `LaurentPoly` in `t`, no unit. It is symmetric in positive and negative powers, with value 1 at `t = 1`.

**Errors:** `Error::InvalidInput`: the diagram has more than one loop or more than 20 crossings. Use a knot diagram with at most 20 crossings. `Error::NoValue`: an intermediate value or the result exceeds storage, or the Alexander minor cannot be normalized. Try a simpler diagram of the same knot.

**Example:**

```rust
use ricemath_knots::{BraidWord, alexander_polynomial, braid_closure};
let figure_eight = braid_closure(&BraidWord::new(3, &[1, -2, 1, -2])?)?;
let alexander = alexander_polynomial(&figure_eight)?;
let (c, low) = (alexander.coefficients(), alexander.low_exponent());
println!("{c:?} from t^{low:?}");
```

```text
[-1, 3, -1] from t^Some(-1)
```

**Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

### `conway_polynomial`

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Call:**

```rust,ignore
pub fn conway_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: One loop only, 0 to 20 crossings.

**Result:** `LaurentPoly` in `z`, no unit. It uses the variable `z = t^(1/2) - t^(-1/2)`.

**Errors:** `Error::InvalidInput`: the diagram has more than one loop or more than 20 crossings. Use a knot diagram with at most 20 crossings. `Error::NoValue`: an intermediate value or the result exceeds storage, or the Alexander minor cannot be normalized. Try a simpler diagram of the same knot.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, conway_polynomial};
let figure_eight = braid_closure(&BraidWord::new(3, &[1, -2, 1, -2])?)?;
let conway = conway_polynomial(&figure_eight)?;
let (c, low) = (conway.coefficients(), conway.low_exponent());
println!("{c:?} from z^{low:?}");
```

```text
[1, 0, -1] from z^Some(0)
```

**Method:** It computes the Alexander polynomial and writes it in `z`.

### `knot_determinant`

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Call:**

```rust,ignore
pub fn knot_determinant(pd: &PdCode) -> Result<u64, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: One loop only, 0 to 20 crossings.

**Result:** `u64`, no unit. The knot determinant.

**Errors:** `Error::InvalidInput`: the diagram has more than one loop or more than 20 crossings. Use a knot diagram with at most 20 crossings. `Error::NoValue`: an intermediate value or the result exceeds storage, or the Alexander minor cannot be normalized. Try a simpler diagram of the same knot.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, knot_determinant};
let figure_eight = braid_closure(&BraidWord::new(3, &[1, -2, 1, -2])?)?;
println!("{}", knot_determinant(&figure_eight)?);
```

```text
5
```

**Method:** It takes the absolute value of the Alexander polynomial at -1.

### `arf_invariant`

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Call:**

```rust,ignore
pub fn arf_invariant(pd: &PdCode) -> Result<u8, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: One loop only, 0 to 20 crossings.

**Result:** `u8`, no unit. 0 or 1.

**Errors:** `Error::InvalidInput`: the diagram has more than one loop or more than 20 crossings. Use a knot diagram with at most 20 crossings. `Error::NoValue`: an intermediate value or the result exceeds storage, or the Alexander minor cannot be normalized. Try a simpler diagram of the same knot.

**Example:**

```rust
use ricemath_knots::{BraidWord, arf_invariant, braid_closure};
let figure_eight = braid_closure(&BraidWord::new(3, &[1, -2, 1, -2])?)?;
println!("{}", arf_invariant(&figure_eight)?);
```

```text
1
```

**Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

### `kauffman_bracket`

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Call:**

```rust,ignore
pub fn kauffman_bracket(pd: &PdCode) -> Result<LaurentPoly, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 24 crossings.

**Result:** `LaurentPoly` in `A`, no unit. The unknot has bracket 1. The loop factor is `-A^2 - A^(-2)`. Read a coefficient with `coefficient(e)`.

**Errors:** `Error::InvalidInput`: the diagram has more than 24 crossings. Use at most 24 crossings. `Error::NoValue`: an intermediate value, a coefficient or the polynomial span exceeds storage. Try a simpler diagram of the same link.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, kauffman_bracket};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
let bracket = kauffman_bracket(&trefoil)?;
let (c, low) = (bracket.coefficients(), bracket.low_exponent());
println!("{c:?} from A^{low:?}");
```

```text
[1, 0, 0, 0, -1, 0, 0, 0, 0, 0, 0, 0, -1] from A^Some(-7)
```

**Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

### `jones_polynomial`

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Call:**

```rust,ignore
pub fn jones_polynomial(pd: &PdCode) -> Result<LaurentPoly, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 24 crossings.

**Result:** `LaurentPoly` in `s`, where `s = t^(1/2)`, no unit. The unknot has value 1. The normalization is `V = (-A^3)^(-w) * bracket`, with `A = t^(-1/4)` and writhe `w`.

**Errors:** `Error::InvalidInput`: the diagram has more than 24 crossings. Use at most 24 crossings. `Error::NoValue`: an intermediate value, a coefficient or the polynomial span exceeds storage. Try a simpler diagram of the same link.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, jones_polynomial};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
let jones = jones_polynomial(&trefoil)?;
let (c, low) = (jones.coefficients(), jones.low_exponent());
println!("{c:?} from s^{low:?}");
```

```text
[1, 0, 0, 0, 1, 0, -1] from s^Some(2)
```

**Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

### `homfly_polynomial`

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Call:**

```rust,ignore
pub fn homfly_polynomial(pd: &PdCode) -> Result<Poly2, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 20 crossings.

**Result:** `Poly2` in `v` and `z`, no unit. The unknot has value 1. The crossing rule is `v^(-1) P(L+) - v P(L-) = z P(L0)`. Here `L+` and `L-` differ at one crossing; `L0` smooths that crossing. Read it with `coefficient(v_exp, z_exp)`.
A polynomial in two variables is a sum of terms such as `2 * v^2 * z^2`.
`Poly2` has private fields and `i64` coefficients, with no unit.
It stores powers of `v` in `-32..=31` and powers of `z` in `-12..=19`.
`v_range()` and `z_range()` return `Option<(i32, i32)>`: the lowest and highest powers.
They return `None` for the zero polynomial. `coefficient(v_exp, z_exp)` returns zero outside the stored range.


**Errors:** `Error::InvalidInput`: the diagram has more than 20 crossings. Use at most 20 crossings. `Error::NoValue`: a coefficient or an intermediate value overflows, or a power falls outside the `Poly2` window. Try a simpler diagram of the same link.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, homfly_polynomial};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
let homfly = homfly_polynomial(&trefoil)?;
println!("{:?} {:?}", homfly.v_range(), homfly.z_range());
```

```text
Some((2, 4)) Some((0, 2))
```

**Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

### `braid_index_lower_bound`

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Call:**

```rust,ignore
pub fn braid_index_lower_bound(pd: &PdCode) -> Result<usize, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 20 crossings.

**Result:** `usize`, no unit. A lower bound of the braid index, not always the exact value.

**Errors:** `Error::InvalidInput`: the diagram has more than 20 crossings. Use at most 20 crossings. `Error::NoValue`: a coefficient or an intermediate value overflows, or a power falls outside the `Poly2` window. Try a simpler diagram of the same link. An empty HOMFLY-PT power range also gives `Error::NoValue`.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, braid_index_lower_bound};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", braid_index_lower_bound(&trefoil)?);
```

```text
2
```

**Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

### `is_alternating`

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Call:**

```rust,ignore
pub fn is_alternating(pd: &PdCode) -> bool
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `bool`, no unit. `true` when the diagram alternates.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, is_alternating};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", is_alternating(&trefoil));
```

```text
true
```

**Method:** It follows each loop and checks that each crossing swaps over and under.

### `kink_count`

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Call:**

```rust,ignore
pub fn kink_count(pd: &PdCode) -> usize
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `usize`, no unit. The number of kinks.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, kink_count};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", kink_count(&trefoil));
```

```text
0
```

**Method:** It looks for a crossing whose two edges join each other.

### `remove_kinks`

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Call:**

```rust,ignore
pub fn remove_kinks(pd: &PdCode) -> Result<(PdCode, usize), Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `(PdCode, usize)`, no unit. The first item is the new diagram. The second counts extra crossing-free circles dropped during smoothing. It does not count the removed kinks.

**Errors:** `Error::InvalidInput`: a smoothing cannot form a supported diagram. Use a diagram whose intermediate smoothings have valid labels and directions.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, remove_kinks};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
let (clean, dropped) = remove_kinks(&trefoil)?;
let n = clean.crossing_count();
println!("{n} crossings, {dropped} circles dropped");
```

```text
3 crossings, 0 circles dropped
```

**Method:** It smooths the crossing of each kink, one at a time, until none is left.

### `mirror`

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Call:**

```rust,ignore
pub fn mirror(pd: &PdCode) -> PdCode
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `PdCode`, no unit. The mirror image.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, mirror, writhe};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
let image = mirror(&trefoil);
println!("{}", writhe(&image));
```

```text
-3
```

**Method:** It swaps the over and under strand at each crossing.

### `is_plus_adequate`

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Call:**

```rust,ignore
pub fn is_plus_adequate(pd: &PdCode) -> bool
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `bool`, no unit. `true` when the two arcs at each crossing belong to different circles in the all-A smoothing. This is the plus adequacy test. A-smoothing joins `(a, b)` and `(c, d)` in each PD crossing.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, is_plus_adequate};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", is_plus_adequate(&trefoil));
```

```text
true
```

**Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

### `is_minus_adequate`

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Call:**

```rust,ignore
pub fn is_minus_adequate(pd: &PdCode) -> bool
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `bool`, no unit. `true` when the two arcs at each crossing belong to different circles in the all-B smoothing. This is the minus adequacy test. B-smoothing joins `(a, d)` and `(b, c)` in each PD crossing.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, is_minus_adequate};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", is_minus_adequate(&trefoil));
```

```text
true
```

**Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

### `all_a_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Call:**

```rust,ignore
pub fn all_a_state_circles(pd: &PdCode) -> usize
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `usize`, no unit. The circle count of the all-A state.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, all_a_state_circles, braid_closure};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", all_a_state_circles(&trefoil));
```

```text
2
```

**Method:** It joins the edges of each smoothing and counts the groups.

### `all_b_state_circles`

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Call:**

```rust,ignore
pub fn all_b_state_circles(pd: &PdCode) -> usize
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `usize`, no unit. The circle count of the all-B state.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, all_b_state_circles, braid_closure};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", all_b_state_circles(&trefoil));
```

```text
3
```

**Method:** It joins the edges of each smoothing and counts the groups.

### `fox_coloring_count`

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Call:**

```rust,ignore
pub fn fox_coloring_count(pd: &PdCode, p: u32) -> Result<u128, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.
- `p`: type `u32`; unit none. The modulus. Limits: A prime below 65536.

**Result:** `u128`, no unit. The colouring count, with the one-colour colourings.

**Errors:** `Error::InvalidInput`: `p` is not a prime below 65536. Use a prime from 2 to 65521. `Error::NoValue`: the count exceeds `u128`. Use a smaller prime, or use `is_fox_colorable` if you only need a yes or no result.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, fox_coloring_count};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", fox_coloring_count(&trefoil, 3)?);
```

```text
9
```

**Method:** It solves the colour rule as a set of linear equations modulo `p`.

### `fox_coloring_count_mod`

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Call:**

```rust,ignore
pub fn fox_coloring_count_mod(
    pd: &PdCode,
    n: u32,
) -> Result<u128, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.
- `n`: type `u32`; unit none. The modulus. Limits: From 2 to 65535.

**Result:** `u128`, no unit. The colouring count.

**Errors:** `Error::InvalidInput`: `n` is outside 2 to 65535. Use a modulus in that range. `Error::NoValue`: the count exceeds `u128`. Use a smaller modulus, or use `is_fox_colorable` if you only need a yes or no result.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, fox_coloring_count_mod};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", fox_coloring_count_mod(&trefoil, 4)?);
```

```text
4
```

**Method:** It reduces the equations for each prime power of `n` and combines the results.

### `is_fox_colorable`

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Call:**

```rust,ignore
pub fn is_fox_colorable(pd: &PdCode, n: u32) -> Result<bool, Error>
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.
- `n`: type `u32`; unit none. The modulus. Limits: From 2 to 65535.

**Result:** `bool`, no unit. `true` when a Fox colouring with two or more colours exists.

**Errors:** `Error::InvalidInput`: `n` is outside 2 to 65535. Use a modulus in that range. This function avoids count overflow.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, is_fox_colorable};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", is_fox_colorable(&trefoil, 3)?);
```

```text
true
```

**Method:** It compares prime-power kernel sizes with the one-colour count without forming the full count.

### `is_tricolorable`

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Call:**

```rust,ignore
pub fn is_tricolorable(pd: &PdCode) -> bool
```

**Inputs:**

- `pd`: type `&PdCode`; unit none. A checked planar diagram code. Limits: 0 to 64 crossings.

**Result:** `bool`, no unit. `true` when a Fox 3-colouring with two or more colours exists.

**Errors:** This function gives no error.

**Example:**

```rust
use ricemath_knots::{BraidWord, braid_closure, is_tricolorable};
let trefoil = braid_closure(&BraidWord::new(2, &[1, 1, 1])?)?;
println!("{}", is_tricolorable(&trefoil));
```

```text
true
```

**Method:** It checks for a colouring modulo 3 that is not constant.

## Errors

The `Error` enum is non-exhaustive. It implements `Display` and `core::error::Error`.

- `Error::InvalidInput { name, reason }`: the input is wrong. Examples: an invalid PD code or braid word, an invalid component index, unequal braid strand counts, a nonprime or out-of-range `p`, a link given to a knot-only function, or a diagram above the crossing limit of a function. Correct the input.
- `Error::NoValue { reason }`: checked arithmetic overflow, a polynomial storage limit or a braid reduction capacity limit. Intermediate overflow can also cause it. Use a smaller diagram or word.

## Number types

Each function `name` uses the input types shown in its signature. For functions with real inputs, `name` takes `f64`, `name_f32` takes `f32` and rounds the result one time, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. A ratio result is exact when its formula uses only addition, subtraction, multiplication, division and whole powers, and every intermediate integer fits in 128 bits. A 64-bit integer that `f64` cannot hold is an error. The complete list is in `docs/number-forms.tsv`.

For example, `area(2.0)` returns `4.0`; `area_f32(2.0_f32)` returns `4.0`; `area_u(2.0)` returns measured output `4.0`; and `area_ratio(2_i32)` returns `Fraction(4, 1)`. Current knot functions take diagrams, braid words, or whole-number parameters, so they do not have these real-number forms.

- Counts, indices and sizes are `usize`. Signed sums are `i32`. Determinants are `u64`. Colouring counts are `u128`. The Arf invariant is `u8`.
- Polynomial coefficients are `i64`. A `LaurentPoly` stores a span of at most 128 coefficients. A `Poly2` holds exponents of `v` in `-32..=31` and of `z` in `-12..=19`.
- Handle reduction has a work capacity of 4096 letters. `handle_reduce` must also fit its output in 64 letters.
- Bracket state sums and HOMFLY-PT skein recursion have exponential cost. The crossing limits are input limits, not timing guarantees.
- All quantities are dimensionless. There are no physical units.

## Accuracy

Every result is an exact integer or an exact integer polynomial, so the crate has no rounding error.

- The [validation report](https://github.com/ricemath/ricemath-knots/blob/main/docs/validation-report.json) has an entry for each documented function that has reference rows. For each function it counts the results that match an independent calculation exactly and the cases that give the expected error. The largest error is 0, because the comparison is for exact equality.
- Some of the error cases come from constructor checks that reject an input before a function call.
- 425 cases also match a second independent calculation (the Alexander polynomial and Fox colourings).
- These counts are the cases that were checked. They are not a guarantee of coverage. The crate makes no claim about speed.

## Sources

The code is new. It follows the mathematical definitions, and it copies no code from another knot program.

- Methods: Kauffman state sum for the bracket and the Jones polynomial; Alexander minor for the Alexander and Conway polynomials; descending skein recursion for HOMFLY-PT; Dehornoy handle reduction for braids; Gaussian elimination over finite fields for Fox colourings.
- The books and papers behind these methods are listed as references. The authors did not read them for this crate, and this page does not claim that they did.
- A free software package (sympy, BSD licence) gave some values for the checks.

See [PROVENANCE.md](https://github.com/ricemath/ricemath-knots/blob/main/PROVENANCE.md) for the table of sources with its "Read" column.

## Release notes

**0.1.2** (2026-12-14): new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.

**0.1.1** (2026-12-08): no change to the functions is recorded in the changelog.
- **0.1.0** (2026-12-08): the first release. It has diagram facts (`component_count`, `writhe`, `linking_number`), braids (`braid_closure`, `exponent_sum`), the bracket and Jones polynomial, Alexander and Conway polynomials, HOMFLY-PT, Dehornoy reduction, Fox colourings, and diagram moves (`mirror`, `seifert_circle_count`, `is_alternating`).

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-knots/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-knots/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
