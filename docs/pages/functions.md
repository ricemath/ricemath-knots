# ricemath-knots

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-knots/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-knots/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-knots/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-knots/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-knots/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-knots/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-knots/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-knots/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-knots/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-knots/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-knots/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-knots/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-knots/blob/main/vb/README.md)

## In plain words

This library tells you facts about [knots](https://en.wikipedia.org/wiki/Knot_theory) and [braids](https://en.wikipedia.org/wiki/Braid_group). You give it a flat drawing of a knot as a list of crossings, and it gives back exact whole numbers and [polynomials](https://en.wikipedia.org/wiki/Polynomial) that tell one knot from another.

Each function `name` uses the input types shown in its signature. For functions with real inputs, `name` takes `f64`, `name_f32` takes `f32` and rounds the result one time, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. A ratio result is exact when its formula uses only addition, subtraction, multiplication, division and whole powers, and every intermediate integer fits in 128 bits. A 64-bit integer that `f64` cannot hold is an error. See `docs/number-forms.tsv` for the complete list. For example, `area(2.0)` returns `4.0`, `area_f32(2.0_f32)` returns `4.0`, `area_u(2.0)` returns `4.0`, and `area_ratio(2_i32)` returns `Fraction(4, 1)`. Current knot functions take diagrams, braid words, or whole-number parameters, so they do not have these real-number forms.

**What you can do with it:**

**What you can do with it:**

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

## Words to know

- **Knot:** a [closed loop of string in space](https://en.wikipedia.org/wiki/Knot_theory). It does not cross itself in space.
- **Link:** several closed loops that may be tangled together ([link](https://en.wikipedia.org/wiki/Link_%28knot_theory%29)). A knot is a link with one loop.
- **Component:** one loop of a link.
- **Unknot:** the [plain loop](https://en.wikipedia.org/wiki/Unknot) with no knot.
- **Trefoil:** the [simplest knot](https://en.wikipedia.org/wiki/Trefoil_knot), with three crossings.
- **Figure-eight knot:** the [simplest knot after the trefoil](https://en.wikipedia.org/wiki/Figure-eight_knot_%28mathematics%29), with four crossings.
- **Hopf link:** the [simplest link](https://en.wikipedia.org/wiki/Hopf_link): two loops that pass through each other once.
- **Diagram:** a flat drawing of a knot or link. At each place where the string crosses itself, one part goes over and one part goes under.
- **Crossing:** a place in a diagram where one part of the string passes over another part.
- **Edge:** a piece of string between two undercrossings. Each edge has a number (a label).
- **Arc:** one piece of string from one under pass to the next. The Fox colouring gives one number to each arc.
- **PD code:** a list of crossings. Each crossing is four edge labels. PD means "planar diagram" (<abbr title="A drawing on a flat sheet. The string may cross itself only at the crossings.">planar</abbr> is the flat drawing).
- **Orientation:** a direction of travel along each loop.
- **Writhe:** the sum of the signs of all crossings ([writhe](https://en.wikipedia.org/wiki/Writhe)). A crossing has the sign +1 or -1, by the way the two parts turn.
- **Linking number:** [half the signed count](https://en.wikipedia.org/wiki/Linking_number) of the crossings between two loops.
- **Braid:** several strands that go up and cross each other ([braid group](https://en.wikipedia.org/wiki/Braid_group)). They never turn back.
- **Braid word:** a list of numbers that tells which neighbouring strands cross, and in which way. The letter `i` is the generator sigma_i: strands `i` and `i+1` cross. The letter `-i` is its inverse.
- **Closure of a braid:** the loop that you get when you join the top ends of a braid to its bottom ends.
- **Mirror image:** the diagram with every crossing changed from over to under ([chirality](https://en.wikipedia.org/wiki/Chirality_%28mathematics%29) asks if a knot equals its mirror image).
- **Kink:** a small twist in a loop. It makes one extra crossing that you can remove (a [Reidemeister move](https://en.wikipedia.org/wiki/Reidemeister_move) of type I).
- **Smoothing:** the cut and reconnect of a crossing so that the two parts do not cross. The A smoothing and the B smoothing are the two ways to do it without looking at the direction of the string.
- **State:** one choice of A or B smoothing at every crossing.
- **Seifert circle:** a circle that you get when you smooth every crossing of an oriented diagram along its direction ([Seifert surface](https://en.wikipedia.org/wiki/Seifert_surface)).
- **Invariant:** a number or formula that does not change when you move the string without a cut ([knot invariant](https://en.wikipedia.org/wiki/Knot_invariant)).
- **Polynomial:** a sum of powers of a letter ([polynomial](https://en.wikipedia.org/wiki/Polynomial)), for example 2t - 3 + t^2. The library gives the whole number in front of each power.
- **Laurent polynomial:** a [polynomial](https://en.wikipedia.org/wiki/Laurent_polynomial) that may also have negative powers, for example t^-1 + 1.
- **Alexander polynomial:** a knot invariant from the [Alexander matrix](https://en.wikipedia.org/wiki/Alexander_polynomial) of a diagram.
- **Conway polynomial:** the [same information](https://en.wikipedia.org/wiki/Alexander_polynomial) as the Alexander polynomial, in the letter `z`.
- **Jones polynomial:** a knot invariant that you get from the Kauffman bracket and the writhe ([Jones polynomial](https://en.wikipedia.org/wiki/Jones_polynomial)).
- **Kauffman bracket:** a [sum over all states](https://en.wikipedia.org/wiki/Bracket_polynomial) of a diagram. It is not yet an invariant.
- **HOMFLY-PT polynomial:** a knot invariant in two letters, `v` and `z`, from a [skein relation](https://en.wikipedia.org/wiki/HOMFLY_polynomial). A skein relation links a crossing, its change and its smoothing.
- **Determinant of a knot:** a whole number that you get from the Alexander polynomial ([determinant](https://en.wikipedia.org/wiki/Determinant) of a matrix is the base idea).
- **Arf invariant:** 0 or 1. It is a property of a knot ([Arf invariant of a knot](https://en.wikipedia.org/wiki/Arf_invariant_of_a_knot)).
- **Fox colouring:** a way to give each arc a number modulo n, so that a rule holds at each crossing ([Fox n-coloring](https://en.wikipedia.org/wiki/Fox_n-coloring)). The rule is: twice the over arc equals the sum of the two under arcs, modulo n.
- **Modulo n:** you count in a circle of n numbers, from 0 to n-1 ([modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic)).
- **Prime:** a whole number above 1 that only 1 and itself divide ([prime number](https://en.wikipedia.org/wiki/Prime_number)).
- **Tricolourable:** a diagram that has a Fox colouring modulo 3 with at least two different numbers ([tricolorability](https://en.wikipedia.org/wiki/Tricolorability)).
- **Alternating diagram:** a diagram where the string goes over, under, over, under all along each loop ([alternating knot](https://en.wikipedia.org/wiki/Alternating_knot)).
- **Adequate diagram:** a diagram that passes a simple test on its smoothings. The functions below give the test.
- **Handle reduction:** a step-by-step method that makes a braid word shorter ([Dehornoy](https://en.wikipedia.org/wiki/Dehornoy_order)). It does not change the braid.
- **Burau matrix:** a table of Laurent polynomials that a braid word gives ([Burau representation](https://en.wikipedia.org/wiki/Burau_representation)).
- **Dehornoy order:** a way to say that one braid is smaller than another ([Dehornoy order](https://en.wikipedia.org/wiki/Dehornoy_order)).
- **Gaussian elimination:** the school method that solves linear equations by row steps ([Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination)).
- **Crossing limit:** the largest number of crossings that a function accepts. It protects you from a very long run.

## How the parts fit together

Most work has three steps. First you make a diagram. Then you ask it a question. Last you read the answer.

![A map of the functions. A braid word goes through braid_closure to a PD code. A PD code can also come from PdCode::new or PdCode::from_oriented. The PD code feeds the groups: facts, polynomial invariants, tests and changes, and Fox colourings. The braid functions work on the braid word directly.](../images/how-the-parts-fit.svg)

- **Make the input.** Use [PdCode::new](#pdcodenew) when you have crossing lists, and [PdCode::from_oriented](#pdcodefrom_oriented) when you know the direction of each strand. Use [BraidWord::new](#braidwordnew) and then [braid_closure](#braid_closure) when you have a braid.
- **Facts about a diagram** ([component_count](#component_count), [writhe](#writhe), [linking_number](#linking_number), [seifert_circle_count](#seifert_circle_count)). Quick to compute. Call [component_count](#component_count) first: it tells you if the diagram is a knot (1 loop) or a link.
- **Polynomial invariants.** [alexander_polynomial](#alexander_polynomial) feeds [conway_polynomial](#conway_polynomial), [knot_determinant](#knot_determinant) and [arf_invariant](#arf_invariant). [kauffman_bracket](#kauffman_bracket) and [writhe](#writhe) feed [jones_polynomial](#jones_polynomial). [homfly_polynomial](#homfly_polynomial) feeds [braid_index_lower_bound](#braid_index_lower_bound). The Alexander functions are for knots only and accept up to 20 crossings. The bracket and Jones accept up to 24 crossings, and HOMFLY-PT accepts up to 20.
- **Tests and changes.** [kink_count](#kink_count) and [remove_kinks](#remove_kinks) make a diagram smaller before the slow polynomials. [mirror](#mirror) and [PdCode::switched](#pdcodeswitched) change crossings. [is_alternating](#is_alternating), [is_plus_adequate](#is_plus_adequate) and [is_minus_adequate](#is_minus_adequate) test the shape of a diagram. [all_a_state_circles](#all_a_state_circles) and [all_b_state_circles](#all_b_state_circles) give the circle counts that the adequacy tests use.
- **Fox colourings.** Use [is_tricolorable](#is_tricolorable) for a quick yes or no with 3 colours. Use [fox_coloring_count](#fox_coloring_count) for a prime modulus, and [fox_coloring_count_mod](#fox_coloring_count_mod) for any modulus.
- **Braid words.** [handle_reduce](#handle_reduce) is the base of [is_trivial_braid](#is_trivial_braid), [braids_equal](#braids_equal) and [sigma_compare](#sigma_compare). [exponent_sum](#exponent_sum) is the cheap way to get the writhe of a closure. [burau_matrix](#burau_matrix) gives an algebra view of a braid.
- **Ada.** The [Ada page](https://github.com/ricemath/ricemath-knots/blob/main/docs/ada.md) now has the braid-word functions (`handle_reduce`, `is_trivial_braid`, `braids_equal`, `sigma_compare`, `burau_matrix`) and the bracket functions (`kauffman_bracket`, `jones_polynomial`, `all_a_state_circles`, `all_b_state_circles`, `is_plus_adequate`, `is_minus_adequate`). Ada has no output buffer, so `burau_matrix` returns the matrix and has no buffer error.

The usual order of calls for a new knot:

1. Build the diagram.
2. Call [remove_kinks](#remove_kinks) to make it smaller.
3. Call [component_count](#component_count) to see if it is a knot.
4. Call the cheap tests first: [knot_determinant](#knot_determinant), [is_tricolorable](#is_tricolorable).
5. Call the polynomials last: [jones_polynomial](#jones_polynomial) and [homfly_polynomial](#homfly_polynomial). They cost the most work.

Two drawings help to read the PD code and the colourings:

![One crossing with its four labels a, b, c and d. The first picture shows a positive crossing, the second a negative one. The third and fourth pictures show the A smoothing and the B smoothing.](../images/crossing-signs-smoothings.svg)

![One crossing with three arcs x, y and z. The rule 2y = x + z, modulo n, must hold at each crossing of a Fox colouring.](../images/fox-colouring-rule.svg)

The braid of the next picture closes to a trefoil:

![The braid word 1 1 1 on two strands: three positive crossings. Dashed arcs close the braid into a trefoil.](../images/braid-closure-trefoil.svg)

## Facts about a diagram

### component_count

**In plain words:** Tells you how many separate loops the diagram has. You need it to know if you have a knot (one loop) or a link (more loops).

**Inputs:** `pd`: a PD code (a checked list of crossings, 0 to 64 crossings).

**Result:** A whole number: the count of loops. The empty diagram gives 1 (the unknot).

**It fails when:** It does not fail. The PD code is checked when you build it.

**Method:** It follows each loop from edge to edge and counts the loops.

**More detail:** A knot has one component. A [link](https://en.wikipedia.org/wiki/Link_%28knot_theory%29) has two or more. The Hopf link, the simplest link, has 2. The code gives each edge the number of the loop that it lies on. The count is the number of different loop numbers. It reads only the PD code, so it is fast for every valid diagram.

**Sources:** definition; no outside work. Status: complete. Method record: `docs/methods/diagram.md#component_count`.

**How it fits:** Call it first to see if your diagram is a knot or a link. Use it before [linking_number](#linking_number), because the two loop numbers `i` and `j` must be below this count. The knot-only functions such as [alexander_polynomial](#alexander_polynomial) refuse a diagram when this count is not 1.

### writhe

**In plain words:** Tells you the sum of the signs of all crossings. It shows how much the diagram twists. You need it to turn a bracket into a Jones polynomial.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number (positive, zero or negative).

**It fails when:** It does not fail.

**Method:** It adds the sign of each crossing.

**More detail:** A crossing is positive when the over strand turns counterclockwise onto the under strand (the right-hand rule). It adds +1. Other crossings add -1. The [writhe](https://en.wikipedia.org/wiki/Writhe) depends on the diagram, not only on the knot: a small kink changes it by 1. The result lies between -64 and 64. The closure of the braid word `1 1 1` (a trefoil) has writhe 3, and the closure of `1 -2 1 -2` (the figure-eight knot) has writhe 0.

**Sources:** definition; lickorish1997 (not read). Status: complete. Method record: `docs/methods/diagram.md#writhe`.

**How it fits:** [jones_polynomial](#jones_polynomial) uses it to correct the bracket. For a braid, [exponent_sum](#exponent_sum) gives the same number without a diagram. Use [linking_number](#linking_number) when only the crossings between two loops must count. [mirror](#mirror) gives the negative writhe.

### linking_number

**In plain words:** Tells you how many times two loops of a link wind around each other. You need it when a link has two or more loops.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `i` and `j`: the numbers of two loops, counted from 0. Each must be below the loop count, and they must differ.

**Result:** A whole number: half the sum of the signs of the crossings between the two loops.

**It fails when:** `i` is not below the loop count. `j` is not below the loop count, or `j` equals `i`.

**Method:** It adds the signs of the crossings that join loop `i` and loop `j`, and halves the sum.

**More detail:** The [linking number](https://en.wikipedia.org/wiki/Linking_number) counts how many times one loop winds around the other. Only the crossings between loop `i` and loop `j` count. Each one adds +1 or -1, and the sum is halved. These crossings always come in an even number, so the half is a whole number. The two Hopf link loops give 1. The sign changes if you reverse the direction of one loop.

**Sources:** definition; lickorish1997 (not read). Status: complete. Method record: `docs/methods/diagram.md#linking_number`.

**How it fits:** Use [component_count](#component_count) first to know how many loops exist. Use [writhe](#writhe) when all crossings must count, also the ones of a loop with itself. A link with linking number other than 0 cannot be pulled apart.

### seifert_circle_count

**In plain words:** Tells you how many circles you get when you smooth every crossing along the direction of the string. You need it for questions about the genus and the braid index.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number: the count of circles. The empty diagram gives 1.

**It fails when:** It does not fail.

**Method:** It joins the edges that meet at each smoothed crossing and counts the groups.

**More detail:** At each crossing the code joins the incoming under edge to the outgoing over edge, and the incoming over edge to the outgoing under edge. This keeps the direction of the string. The result is a set of disjoint circles, the [Seifert circles](https://en.wikipedia.org/wiki/Seifert_surface). Seifert's method joins them with twisted bands. For a knot with `c` crossings and `s` circles this gives a surface of genus (c - s + 1)/2, and the genus of the knot is at most this number. The closure of the braid word `1 1 1` has 2 circles.

**Sources:** algorithm; seifert1935 (not read), lickorish1997 (not read). Status: gap: source not read (read none, locator missing): seifert1935, lickorish1997. Method record: `docs/methods/moves.md#seifert_circle_count`.

**How it fits:** It uses the same smoothing idea as [PdCode::smoothed](#pdcodesmoothed), but at every crossing at once. [all_a_state_circles](#all_a_state_circles) and [all_b_state_circles](#all_b_state_circles) smooth in the other, unoriented way. [braid_index_lower_bound](#braid_index_lower_bound) gives a bound on the braid index by another route.

## Braids

### braid_closure

**In plain words:** Turns a braid into the diagram of its closed loop. You need it when you have a braid and want a knot invariant.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). Each letter is a whole number with a sign. Its size is from 1 to the strand count minus 1.

**Result:** A PD code of the closure.

**It fails when:** A strand takes part in no letter, so the closure is not a valid diagram.

**Method:** It joins the top of each strand to its bottom and numbers the edges.

**More detail:** Think of the strands as going up. Letter `+i` makes the strand at position `i` cross over the strand at position `i + 1`. Letter `-i` makes it cross under. The code then joins each top end to the bottom end at the same position, which is the [closure of the braid](https://en.wikipedia.org/wiki/Braid_group). The word `1 1 1` on 2 strands gives a trefoil with writhe 3. A strand position that no letter touches would give a circle without a crossing, so the code refuses it.

![The braid word 1 1 1 on two strands: three positive crossings. Dashed arcs close the braid into a trefoil.](../images/braid-closure-trefoil.svg)

**Sources:** algorithm; artin1925 (not read). Status: gap: source not read (read none, locator missing): artin1925. Method record: `docs/methods/braids.md#braid_closure`.

**How it fits:** Build the word with [BraidWord::new](#braidwordnew), then call this function, then pass the diagram to the invariants such as [jones_polynomial](#jones_polynomial) or [alexander_polynomial](#alexander_polynomial). If you only need the writhe of the closure, [exponent_sum](#exponent_sum) is enough.

### exponent_sum

**In plain words:** Tells you the number of positive letters minus the number of negative letters of a braid word. You need it as a quick check of a braid.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** A whole number from -64 to 64.

**It fails when:** It does not fail.

**Method:** It counts the letters by sign.

**More detail:** Each positive letter counts +1 and each negative letter counts -1. The sum is the same as the [writhe](#writhe) of the closure of the braid, and the tests check this. The sum does not change when you apply the braid relations. A word has at most 64 letters, so the result lies between -64 and 64.

**Sources:** definition; artin1925 (not read). Status: complete. Method record: `docs/methods/braids.md#exponent_sum`.

**How it fits:** It is the cheap alternative to calling [braid_closure](#braid_closure) and then [writhe](#writhe). It also helps to check the output of [handle_reduce](#handle_reduce): the reduced word must have the same exponent sum.

### handle_reduce

**In plain words:** Makes a braid word shorter without a change of the braid. You need it when you want a simpler word.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** A new braid word with the same number of strands.

**It fails when:** The work needs more than 4096 letters. The result has more than 64 letters.

**Method:** It uses Dehornoy handle reduction: it removes handles one at a time.

**More detail:** A *handle* is a pair of letters `i` and `-i` (or `-i` and `i`) with no letter `i` or `i - 1` between them. The code finds the handle that ends first and removes it. It rewrites each letter `i + 1` between the two letters as three letters. It repeats until no handle is left. This is [Dehornoy's handle reduction](https://en.wikipedia.org/wiki/Dehornoy_order). For example, `1 2 -1` becomes `-2 1 2`.

**Sources:** algorithm; dehornoy1997 (not read), artin1947 (not read). Status: gap: source not read (read none, locator missing): dehornoy1997, artin1947. Method record: `docs/methods/dehornoy.md#handle_reduce`.

**How it fits:** [is_trivial_braid](#is_trivial_braid), [braids_equal](#braids_equal) and [sigma_compare](#sigma_compare) all call this reduction. Call it yourself when you want to see the short word. Build the input with [BraidWord::new](#braidwordnew).

### is_trivial_braid

**In plain words:** Tells you if a braid does nothing, so that it is the same as no crossings at all. You need it to test a long word.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters).

**Result:** `true` when the braid is the identity, `false` when it is not.

**It fails when:** The work needs more than 4096 letters.

**Method:** It reduces the word by handle reduction and tests whether no letters stay.

**More detail:** A braid is trivial when its strands can be pulled straight, with no crossing. A word can look complex and still give the trivial braid. For example, `1 -1` gives it. Dehornoy's theorem says that a word is trivial exactly when handle reduction gives the empty word. So the code reduces the word and tests that no letter is left. It fails when the work needs more than 4096 letters.

**Sources:** algorithm; dehornoy1997 (not read). Status: gap: source not read (read none, locator missing): dehornoy1997. Method record: `docs/methods/dehornoy.md#is_trivial_braid`.

**How it fits:** It uses [handle_reduce](#handle_reduce). To compare two words, use [braids_equal](#braids_equal). To order two braids, use [sigma_compare](#sigma_compare).

### braids_equal

**In plain words:** Tells you if two braid words give the same braid, even when they look different. You need it to compare two words.

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `true` when both words give the same braid.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

**Method:** It reduces the word of `a` inverse followed by `b`, and tests whether the result is the identity.

**More detail:** Two braid words give the same braid when the first word followed by the inverse of the second word gives the trivial braid. The code builds `a` inverse followed by `b` and tests whether it reduces to the empty word. For example, the words `1 2 1` and `2 1 2` look different and give the same braid (the [braid relation](https://en.wikipedia.org/wiki/Braid_group)). The two words must use the same number of strands.

**Sources:** algorithm; dehornoy1997 (not read), artin1947 (not read). Status: gap: source not read (read none, locator missing): dehornoy1997, artin1947. Method record: `docs/methods/dehornoy.md#braids_equal`.

**How it fits:** It builds on [handle_reduce](#handle_reduce) and the same test as [is_trivial_braid](#is_trivial_braid). [sigma_compare](#sigma_compare) goes one step further and tells you which braid is smaller.

### sigma_compare

**In plain words:** Tells you which of two braids is smaller in the Dehornoy order. You need it to sort braids.

**Inputs:** `a` and `b`: two braid words with the same number of strands (2 to 16). Each has 0 to 64 letters.

**Result:** `Less`, `Equal` or `Greater`.

**It fails when:** The two words have different numbers of strands. The work needs more than 4096 letters.

**Method:** It reduces `a` inverse followed by `b` and reads the sign of the first letter of the result.

**More detail:** The [Dehornoy order](https://en.wikipedia.org/wiki/Dehornoy_order) is a way to put all braids on the same number of strands in one line, from smaller to larger. The code reduces `a` inverse followed by `b`. If the result is empty, the braids are equal. Otherwise the letters with the smallest absolute value all have the same sign (a theorem of Dehornoy). A positive sign means that `a` is smaller than `b`. A negative sign means that `a` is greater.

**Sources:** algorithm; dehornoy1997 (not read). Status: gap: source not read (read none, locator missing): dehornoy1997. Method record: `docs/methods/dehornoy.md#sigma_compare`.

**How it fits:** It uses [handle_reduce](#handle_reduce). Use [braids_equal](#braids_equal) when you only need a yes or no. Both words need the same strand count.

### burau_matrix

**In plain words:** Gives you the Burau matrix of a braid: a table of polynomials that describes the braid. You need it for algebra work on braids.

**Inputs:** `b`: a braid word (2 to 16 strands, 0 to 64 letters). `out`: a buffer for the table, with at least strands times strands entries.

**Result:** The count of entries written. The table goes in `out`, row by row.

**It fails when:** `out` is too short. A coefficient or a polynomial is too large for its type.

**Method:** It multiplies one small matrix for each letter.

**More detail:** The [Burau representation](https://en.wikipedia.org/wiki/Burau_representation) turns each braid into a square table of [Laurent polynomials](https://en.wikipedia.org/wiki/Laurent_polynomial) in `t`. The code uses the unreduced form, with one row and one column for each strand. It starts with the identity table and multiplies it by one small table for each letter. A table with `n` strands has `n` times `n` entries, and the result tells you how many were written. Two words for the same braid give the same table.

**Sources:** published; burau1935 (not read), birman1975 (not read). Status: gap: source not read (read none, locator missing): burau1935, birman1975. Method record: `docs/methods/dehornoy.md#burau_matrix`.

**How it fits:** It works on a [BraidWord](#braidwordnew) and does not need a diagram. Each entry is a Laurent polynomial, the same type as the output of [alexander_polynomial](#alexander_polynomial). To test if two words give the same braid, use [braids_equal](#braids_equal).

## Polynomial invariants of a knot or link

### alexander_polynomial

**In plain words:** Gives you the Alexander polynomial, a formula that is the same for the same knot. You need it to tell two knots apart.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A Laurent polynomial in `t`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

**Method:** It builds the Alexander matrix, removes one row and one column, and takes the determinant exactly.

**More detail:** The [Alexander polynomial](https://en.wikipedia.org/wiki/Alexander_polynomial) is a knot invariant: moving the string without a cut does not change it. The code cuts the knot into arcs and writes one linear equation for each crossing, with the terms `1 - t`, `t` and `-1`. It removes one row and one column of the table and takes the determinant. It computes the determinant exactly: it evaluates it modulo the prime 2^61 - 1 at the points `t = 0, 1, ..., m`, interpolates ([Newton interpolation](https://en.wikipedia.org/wiki/Newton_polynomial)) and lifts the result to whole numbers. Last it multiplies by a power of `t` and a sign, so that the lowest power is minus the highest power and the value at `t = 1` is +1. The trefoil gives `t^-1 - 1 + t`, and the unknot gives 1.

**Sources:** published; alexander1928 (not read), lickorish1997 (not read), burau1935 (not read). Status: gap: source not read (read none, locator missing): alexander1928, lickorish1997, burau1935. Method record: `docs/methods/alexander.md#alexander_polynomial`.

**How it fits:** It is the base of [conway_polynomial](#conway_polynomial), [knot_determinant](#knot_determinant) and [arf_invariant](#arf_invariant). It sees less than [jones_polynomial](#jones_polynomial) and [homfly_polynomial](#homfly_polynomial) for many knots, but it is fast and works up to 20 crossings. Make the diagram with [PdCode::new](#pdcodenew) or [braid_closure](#braid_closure).

### conway_polynomial

**In plain words:** Gives you the Conway polynomial, the same knot formula in another letter. You need it when you want small whole numbers in front of the powers of `z`.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A polynomial in `z`. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type, or the result has too many terms.

**Method:** It computes the Alexander polynomial and writes it in `z`.

**More detail:** The [Conway polynomial](https://en.wikipedia.org/wiki/Alexander_polynomial) holds the same information as the Alexander polynomial, in another letter. The change is `z = t^(1/2) - t^(-1/2)`. The code writes each `t^k + t^-k` as a polynomial in `z^2 + 2`, so the result has whole-number coefficients with the powers of `z` from 0 up. The trefoil gives `1 + z^2`. The unknot gives 1.

**Sources:** published; conway1970 (not read), alexander1928 (not read). Status: gap: source not read (read none, locator missing): conway1970, alexander1928. Method record: `docs/methods/alexander.md#conway_polynomial`.

**How it fits:** It calls [alexander_polynomial](#alexander_polynomial) first. [arf_invariant](#arf_invariant) reads one coefficient of it. For a single number, use [knot_determinant](#knot_determinant).

### knot_determinant

**In plain words:** Gives you one whole number of a knot. You need it as a quick test: different numbers mean different knots.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** A whole number. The unknot gives 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. The number is too large for its type.

**Method:** It takes the absolute value of the Alexander polynomial at -1.

**More detail:** The determinant is the absolute value of the Alexander polynomial at `t = -1`. The trefoil gives 3. The unknot gives 1. Two knots with different determinants are different knots. Two knots with the same determinant may still differ. The result is a `u64` whole number.

**Sources:** definition; lickorish1997 (not read). Status: complete. Method record: `docs/methods/alexander.md#knot_determinant`.

**How it fits:** It uses [alexander_polynomial](#alexander_polynomial). A related count for the trefoil is the number of Fox 3-colourings in [fox_coloring_count](#fox_coloring_count) (9, with 3 of them using one colour).

### arf_invariant

**In plain words:** Tells you the Arf invariant of a knot: 0 or 1. You need it to tell apart some knots that other numbers do not separate.

**Inputs:** `pd`: a PD code of a knot (one loop), with 0 to 20 crossings.

**Result:** 0 or 1.

**It fails when:** The diagram is a link. It has more than 20 crossings. A number is too large for its type.

**Method:** It reads the coefficient of `z` squared in the Conway polynomial, modulo 2.

**More detail:** The [Arf invariant](https://en.wikipedia.org/wiki/Arf_invariant_of_a_knot) of a knot is 0 or 1. The code takes the coefficient of `z^2` in the Conway polynomial and reduces it modulo 2. The trefoil has the coefficient 1, so its Arf invariant is 1. The unknot has the coefficient 0, so its Arf invariant is 0. A knot with Arf invariant 1 is not the unknot.

**Sources:** published; robertello1965 (not read), levine1966 (not read). Status: gap: source not read (read none, locator missing): robertello1965, levine1966. Method record: `docs/methods/alexander.md#arf_invariant`.

**How it fits:** It reads the output of [conway_polynomial](#conway_polynomial). It takes only two values, so use it together with [knot_determinant](#knot_determinant) and the polynomials.

### kauffman_bracket

**In plain words:** Gives you the Kauffman bracket, a raw formula that you make from the diagram. You need it as the first step of the Jones polynomial.

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** A Laurent polynomial in `A`. The unknot gives 1.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

**Method:** It sums over all smoothings of all crossings. That is 2 to the power of the crossing count states.

**More detail:** The [Kauffman bracket](https://en.wikipedia.org/wiki/Bracket_polynomial) is a sum over all ways to smooth every crossing. An A smoothing gets the weight `A` and a B smoothing gets the weight `A^-1`. A state with `L` loops adds a factor `delta^(L - 1)`, with `delta = -A^2 - A^-2`. There are 2 to the power `n` states for `n` crossings, so 24 crossings are the limit. The bracket changes when you add a kink, so it is not a knot invariant by itself. The trefoil of the doc example gives the coefficients 1, -1 and -1 at `A^-7`, `A^-3` and `A^5`.

![One crossing with its four labels a, b, c and d, with the A smoothing and the B smoothing of the crossing.](../images/crossing-signs-smoothings.svg)

**Sources:** published; kauffman1987 (not read), lickorish1997 (not read). Status: gap: source not read (read none, locator missing): kauffman1987, lickorish1997. Method record: `docs/methods/bracket.md#kauffman_bracket`.

**How it fits:** Call [jones_polynomial](#jones_polynomial) when you want the invariant: it multiplies this result by a factor that uses the [writhe](#writhe). [all_a_state_circles](#all_a_state_circles) and [all_b_state_circles](#all_b_state_circles) give the loop counts of the two extreme states.

### jones_polynomial

**In plain words:** Gives you the Jones polynomial, a well known knot formula. You need it to tell a knot from its mirror image, and to tell many knots apart.

**Inputs:** `pd`: a PD code with 0 to 24 crossings. It can be a link.

**Result:** A Laurent polynomial in `s`, where `s` squared is `t`. For a knot all powers are even.

**It fails when:** The diagram has more than 24 crossings. A number is too large, or the result has too many terms.

**Method:** It computes the bracket and multiplies it by a factor that uses the writhe.

**More detail:** The [Jones polynomial](https://en.wikipedia.org/wiki/Jones_polynomial) is a knot invariant with exact whole-number coefficients. The code computes `V = (-A^3)^(-w)` times the bracket, where `w` is the writhe, and replaces `A^k` by `s^(-k/2)`. Here `s` is the square root of `t`, and a knot has only even powers of `s`. The closure of the braid word `1 1 1` gives `t + t^3 - t^4`: the coefficients 1, 1 and -1 at `s^2`, `s^6` and `s^8`. The mirror image of a knot has `t` replaced by `t^-1`, so the Jones polynomial often tells a knot from its mirror image. At most 24 crossings are allowed, and a large case takes some seconds.

**Sources:** published; jones1985 (not read), kauffman1987 (not read). Status: gap: source not read (read none, locator missing): jones1985, kauffman1987. Method record: `docs/methods/bracket.md#jones_polynomial`.

**How it fits:** It calls [kauffman_bracket](#kauffman_bracket) and [writhe](#writhe). For a stronger two-letter invariant, use [homfly_polynomial](#homfly_polynomial). [alexander_polynomial](#alexander_polynomial) needs much less work.

### homfly_polynomial

**In plain words:** Gives you the HOMFLY-PT polynomial, a formula with two letters. It holds more than the Jones and Alexander formulas. You need it for a fine test of two knots.

**Inputs:** `pd`: a PD code with 0 to 20 crossings. It can be a link.

**Result:** A polynomial in `v` and `z` with exact whole coefficients. The powers of `v` run from -32 to 31, and the powers of `z` from -12 to 19.

**It fails when:** The diagram has more than 20 crossings. A coefficient is too large. A power is outside the range.

**Method:** It uses the skein rule: it changes a crossing and smooths it, step by step.

**More detail:** The [HOMFLY-PT polynomial](https://en.wikipedia.org/wiki/HOMFLY_polynomial) obeys the [skein relation](https://en.wikipedia.org/wiki/Skein_relation) `v^-1 P(L+) - v P(L-) = z P(L0)`, and the unknot gives 1. Here `L+` and `L-` differ at one crossing, and `L0` smooths that crossing. The code finds the first crossing that it meets first as an under pass, then changes it and smooths it. A diagram with no such crossing is an unlink (separate circles) and has a known value. The work grows at most as `2^n` for `n` crossings. The closure of the braid word `1 1 1` gives `2 v^2 - v^4 + v^2 z^2`.

**Sources:** published; freyd1985 (not read), jones1987 (not read), lickorish1997 (not read). Status: gap: source not read (read none, locator missing): freyd1985, jones1987, lickorish1997. Method record: `docs/methods/homfly.md#homfly_polynomial`.

**How it fits:** [braid_index_lower_bound](#braid_index_lower_bound) reads the `v` powers of this result. Use [jones_polynomial](#jones_polynomial) when you need up to 24 crossings. Use [remove_kinks](#remove_kinks) first to make the diagram smaller and the work faster.

### braid_index_lower_bound

**In plain words:** Tells you the least number of strands that a braid needs to make this knot. The true number is this number or more. You need it to judge how complex a knot is.

**Inputs:** `pd`: a PD code with 0 to 20 crossings.

**Result:** A whole number, at least 1. The unknot gives 1.

**It fails when:** The diagram has more than 20 crossings. The HOMFLY-PT polynomial does not fit its type.

**Method:** It takes the width of the `v` powers of the HOMFLY-PT polynomial, halves it and adds 1.

**More detail:** The braid index of a knot is the smallest number of strands of a braid whose closure is the knot. The [Morton-Franks-Williams inequality](https://en.wikipedia.org/wiki/Braid_theory) says that the braid index is at least the width of the `v` powers of the HOMFLY-PT polynomial, halved, plus 1. The code computes exactly this lower bound. The unknot gives 1. The trefoil gives 2. The bound is often the exact value, but not always.

**Sources:** published; franks1987 (not read), morton1986 (not read). Status: gap: source not read (read none, locator missing): franks1987, morton1986. Method record: `docs/methods/homfly.md#braid_index_lower_bound`.

**How it fits:** It calls [homfly_polynomial](#homfly_polynomial), so it has the same 20-crossing limit. [seifert_circle_count](#seifert_circle_count) counts the Seifert circles of the diagram that you give.

## Tests and changes on a diagram

### is_alternating

**In plain words:** Tells you if the string goes over, under, over, under all along each loop. You need it because alternating knots have simpler rules.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`. The empty diagram gives `true`.

**It fails when:** It does not fail.

**Method:** It follows each loop and checks that each crossing swaps over and under.

**More detail:** In an [alternating diagram](https://en.wikipedia.org/wiki/Alternating_knot) the string goes over, then under, then over, and so on, all along each loop. The code tests this at each edge: one end of the edge must be an under position and the other end an over position. The empty diagram gives `true`.

**Sources:** definition; no outside work. Status: complete. Method record: `docs/methods/moves.md#is_alternating`.

**How it fits:** It reads the PD code only. A diagram that is not alternating may still show an alternating knot. [is_plus_adequate](#is_plus_adequate) and [is_minus_adequate](#is_minus_adequate) are other tests on the quality of a diagram.

### kink_count

**In plain words:** Tells you how many small twists a diagram has. You need it to see if you can make the diagram simpler.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number.

**It fails when:** It does not fail.

**Method:** It looks for a crossing whose two edges join each other.

**More detail:** A kink is a small loop in the string with one crossing. It is the picture of the first [Reidemeister move](https://en.wikipedia.org/wiki/Reidemeister_move). The code tests each crossing: an edge that leaves the crossing and comes back to it is a kink. A kink does not change the knot, but it changes the writhe and makes the work in the other functions longer.

**Sources:** definition; no outside work. Status: complete. Method record: `docs/methods/moves.md#kink_count`.

**How it fits:** Call [remove_kinks](#remove_kinks) to remove them. Use this count to decide whether it is worth it.

### remove_kinks

**In plain words:** Removes all small twists from a diagram. You need it as a first step, because a diagram with fewer crossings runs faster in the other functions.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A pair: the new diagram and the count of extra circles with no crossing that the smoothing leaves. A diagram without a kink gives 0.

**It fails when:** A smoothing in the work does not give a valid diagram.

**Method:** It smooths the crossing of each kink, one at a time, until none is left.

**More detail:** The code finds the first kink and smooths its crossing with [PdCode::smoothed](#pdcodesmoothed). It repeats this until no kink is left. This applies the first [Reidemeister move](https://en.wikipedia.org/wiki/Reidemeister_move) again and again. Each removed kink costs the bracket and HOMFLY-PT methods a factor of 2 in work, so the result is faster to handle. The second value of the pair is the number of extra circles with no crossing that the smoothing leaves; the diagram alone does not show them. A diagram without a kink comes back unchanged with 0.

**Sources:** algorithm; no outside work. Status: gap: no source named; the spec names Reidemeister 1927, which is not in works.toml. Method record: `docs/methods/moves.md#remove_kinks`.

**How it fits:** Call [kink_count](#kink_count) to see if there is anything to remove. Then pass the new diagram to [jones_polynomial](#jones_polynomial) or [homfly_polynomial](#homfly_polynomial). Removing a kink changes the [writhe](#writhe).

### mirror

**In plain words:** Gives you the mirror image of a diagram. You need it to test if a knot is the same as its mirror image.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A new PD code with each crossing changed from over to under. The labels stay.

**It fails when:** It does not fail.

**Method:** It swaps the over and under strand at each crossing.

**More detail:** The mirror image of a knot is the knot that you see in a mirror. The code changes every crossing, so that over becomes under. The labels do not change. A knot that is not equal to its mirror image is *chiral* ([chirality](https://en.wikipedia.org/wiki/Chirality_%28mathematics%29)). The trefoil is chiral. To test this, compare an invariant such as [jones_polynomial](#jones_polynomial) for the diagram and its mirror: if the two differ, the knot is chiral.

**Sources:** definition; no outside work. Status: complete. Method record: `docs/methods/moves.md#mirror`.

**How it fits:** It does the same as [PdCode::switched](#pdcodeswitched) at every crossing. The [writhe](#writhe) of the mirror is the negative of the writhe of the diagram.

### is_plus_adequate

**In plain words:** Tells you if a diagram passes the plus adequacy test. A diagram that passes it shows its crossing count in the Jones polynomial. You need it to know how good a diagram is.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

**Method:** It smooths each crossing the A way, and tests that the two arcs at each crossing lie on different circles.

**More detail:** A diagram is plus adequate when, after the A-smoothing of every crossing, the two arcs that meet at each crossing lie on different circles. For such a diagram nothing cancels the highest power of `A` in the bracket: it is `n + 2(s - 1)` for `n` crossings and `s` circles in the all-A state. The code smooths every crossing the A way, joins the edges, and tests each crossing.

**Sources:** published; thistlethwaite1988 (not read), lickorish1997 (not read). Status: gap: source not read (read none, locator missing): thistlethwaite1988, lickorish1997. Method record: `docs/methods/bracket.md#is_plus_adequate`.

**How it fits:** Call it together with [is_minus_adequate](#is_minus_adequate). [all_a_state_circles](#all_a_state_circles) gives the circle count of the same state. See [kauffman_bracket](#kauffman_bracket) for the state sum.

### is_minus_adequate

**In plain words:** Tells you if a diagram passes the minus adequacy test. It is the same test with the other smoothing. You need it together with `is_plus_adequate`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

**Method:** It smooths each crossing the B way, and tests that the two arcs at each crossing lie on different circles.

**More detail:** A diagram is minus adequate when, after the B-smoothing of every crossing, the two arcs that meet at each crossing lie on different circles. It is the same test as for the plus case, with the other smoothing. The lowest power of `A` in the bracket then cannot cancel.

**Sources:** published; thistlethwaite1988 (not read), lickorish1997 (not read). Status: gap: source not read (read none, locator missing): thistlethwaite1988, lickorish1997. Method record: `docs/methods/bracket.md#is_minus_adequate`.

**How it fits:** Use it with [is_plus_adequate](#is_plus_adequate). [all_b_state_circles](#all_b_state_circles) gives the circle count of the all-B state.

### all_a_state_circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the A way. You need it for the adequacy tests and for the width of the bracket.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number. The empty diagram gives 1.

**It fails when:** It does not fail.

**Method:** It joins the edges of each smoothing and counts the groups.

**More detail:** The A-smoothing joins the edges `a` with `b`, and `c` with `d`, at each crossing. After all crossings, the code counts the groups of edges that are joined. This is the number of circles in the all-A state of the [Kauffman bracket](https://en.wikipedia.org/wiki/Bracket_polynomial) sum. With `n` crossings, the highest power of `A` that this state can give is `n + 2(s - 1)`, where `s` is this count. The empty diagram gives 1.

**Sources:** definition; kauffman1987 (not read). Status: complete. Method record: `docs/methods/bracket.md#all_a_state_circles`.

**How it fits:** [is_plus_adequate](#is_plus_adequate) uses this smoothing. [all_b_state_circles](#all_b_state_circles) is the other end of the sum. [kauffman_bracket](#kauffman_bracket) sums over every state, not only these two.

### all_b_state_circles

**In plain words:** Tells you how many circles you get when you smooth every crossing the B way. You need it together with `all_a_state_circles`.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** A whole number. The empty diagram gives 1.

**It fails when:** It does not fail.

**Method:** It joins the edges of each smoothing and counts the groups.

**More detail:** The B-smoothing joins the edges `a` with `d`, and `b` with `c`, at each crossing. After all crossings, the code counts the groups of edges that are joined. This is the number of circles in the all-B state of the Kauffman bracket sum. It gives the lowest possible power of `A` in the same way as the all-A count gives the highest. The empty diagram gives 1.

**Sources:** definition; kauffman1987 (not read). Status: complete. Method record: `docs/methods/bracket.md#all_b_state_circles`.

**How it fits:** Use it together with [all_a_state_circles](#all_a_state_circles). [is_minus_adequate](#is_minus_adequate) uses this smoothing.

## Fox colourings

### fox_coloring_count

**In plain words:** Tells you how many ways you can colour the edges with numbers modulo a prime so that the colour rule holds at each crossing. You need it to tell knots apart.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `p`: a prime from 2 to 65535.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `p`.

**It fails when:** `p` is not a prime below 65536. The count does not fit its type.

**Method:** It solves the colour rule as a set of linear equations modulo `p`.

**More detail:** A [Fox colouring](https://en.wikipedia.org/wiki/Fox_n-coloring) gives each arc a number modulo `p`, so that at each crossing twice the number of the over arc equals the sum of the numbers of the two under arcs. The code writes this as one linear equation for each crossing and finds the rank of the table by [Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) modulo `p`. The count is `p` to the power (arcs minus rank). It includes the `p` colourings that use one colour only. The unknot gives `p`, and the trefoil with `p = 3` gives 9. The count is a knot invariant.

![One crossing with three arcs x, y and z. The rule 2y = x + z, modulo n, must hold at each crossing.](../images/fox-colouring-rule.svg)

**Sources:** derived; przytycki1998 (not read). Status: complete. Method record: `docs/methods/colorings.md#fox_coloring_count`.

**How it fits:** [is_tricolorable](#is_tricolorable) is the quick test for `p = 3`. [fox_coloring_count_mod](#fox_coloring_count_mod) accepts a modulus that is not prime. [is_fox_colorable](#is_fox_colorable) answers yes or no.

### fox_coloring_count_mod

**In plain words:** Tells you the same count for any modulus, not only a prime. You need it when you work modulo 4, 6 or 9.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** A whole number. It includes the colourings that use one colour only. The unknot gives `n`.

**It fails when:** `n` is outside the range 2 to 65535. The count does not fit its type.

**Method:** It reduces the equations for each prime power of `n` and combines the results.

**More detail:** It counts the same colourings, but the modulus `n` may be any whole number from 2 to 65535. The code splits `n` into prime powers, counts the colourings for each prime power, and multiplies the counts (the [Chinese remainder theorem](https://en.wikipedia.org/wiki/Chinese_remainder_theorem) shows that this is right). A modulus such as 4 or 9 can tell apart knots that no prime modulus separates.

**Sources:** algorithm; przytycki1998 (not read). Status: gap: source not read (read none, locator missing): przytycki1998. Method record: `docs/methods/colorings.md#fox_coloring_count_mod`.

**How it fits:** For a prime `n`, it gives the same result as [fox_coloring_count](#fox_coloring_count). [is_fox_colorable](#is_fox_colorable) gives a yes or no and avoids a count that is too large.

### is_fox_colorable

**In plain words:** Tells you if a diagram has a colouring with at least two different colours modulo `n`. You need it for a quick yes or no.

**Inputs:** `pd`: a PD code (0 to 64 crossings). `n`: a whole number from 2 to 65535.

**Result:** `true` or `false`.

**It fails when:** `n` is outside the range 2 to 65535.

**Method:** It compares the number of colourings with the number of one-colour ones.

**More detail:** A diagram is Fox colourable modulo `n` when it has a colouring with at least two different colours. The colourings with one colour always exist. So the code compares the count from [fox_coloring_count_mod](#fox_coloring_count_mod) with the number of one-colour colourings, which is `n`. The unknot is never colourable in this sense.

**Sources:** algorithm; przytycki1998 (not read). Status: gap: source not read (read none, locator missing): przytycki1998. Method record: `docs/methods/colorings.md#is_fox_colorable`.

**How it fits:** Use [is_tricolorable](#is_tricolorable) for `n = 3`. Use [fox_coloring_count_mod](#fox_coloring_count_mod) when you need the whole count.

### is_tricolorable

**In plain words:** Tells you if a diagram can be coloured with three colours and at least two different colours. You need it to prove that a knot is not the unknot.

**Inputs:** `pd`: a PD code (0 to 64 crossings).

**Result:** `true` or `false`.

**It fails when:** It does not fail.

**Method:** It checks for a colouring modulo 3 that is not constant.

**More detail:** A diagram is [tricolourable](https://en.wikipedia.org/wiki/Tricolorability) when you can colour its arcs with three colours so that, at each crossing, the three arcs have all one colour or all different colours, and at least two colours appear. The code tests that the nullity of the colouring table over the field with 3 elements is at least 2. It does not compute a power of 3, so it never overflows. The unknot is not tricolourable, so a tricolourable diagram is a knot that is not the unknot. The trefoil is tricolourable.

**Sources:** derived; przytycki1998 (not read). Status: complete. Method record: `docs/methods/colorings.md#is_tricolorable`.

**How it fits:** It is the quick form of [fox_coloring_count](#fox_coloring_count) with `p = 3`, and of [is_fox_colorable](#is_fox_colorable) with `n = 3`.

## R

The R package has every function of this page, with the same names. It takes a diagram as an integer matrix made with `pd_code()` and a braid as a list made with `braid_word()`. It returns exact results: polynomials as a list with `low` and `coeffs`, and Fox colouring counts as decimal strings. There is no `_f32` form. A rejected input stops with an R error of class `ricemath_knots_error`. Read the [R page](https://github.com/ricemath/ricemath-knots/blob/main/r/README.md) for units, errors and one example with its real output for each function.

## Building the inputs

### PdCode::new

**In plain words:** Builds a PD code from a list of crossings. You need it as the first step for most functions above.

**Inputs:** `crossings`: a list of 0 to 64 crossings. Each crossing has four edge labels (whole numbers). Each label must appear exactly twice.

**Result:** A checked PD code.

**It fails when:** There are more than 64 crossings. A label is not used exactly twice. The diagram is not flat. The labels do not give one direction for each loop.

**Method:** It checks the rules and finds the direction and sign of each crossing from the labels.

**More detail:** A [PD code](https://en.wikipedia.org/wiki/Knot_theory) lists each crossing as `[a, b, c, d]`. The label `a` is the incoming under edge. The labels `b`, `c` and `d` follow counterclockwise around the crossing, so `c` is the outgoing under edge. The labels are `1` to `2n`, and each appears twice. The code checks that the diagram is flat (planar) and finds the direction of each loop and the sign of each crossing. For example, `[[4, 2, 5, 1], [2, 6, 3, 5], [6, 4, 1, 3]]` is a trefoil, and `[[3, 2, 4, 1], [2, 3, 1, 4]]` is the Hopf link.

![One crossing with its four labels a, b, c and d: a is the incoming under edge. The first two pictures show a positive and a negative crossing.](../images/crossing-signs-smoothings.svg)

**Sources:** algorithm; no outside work. Status: gap: no source named; the planarity test by Euler formula is not derived. Method record: `docs/methods/pd.md#pdcodenew`.

**How it fits:** Use it when your data already has PD labels. Use [PdCode::from_oriented](#pdcodefrom_oriented) when you know the direction of each strand. The result goes into every function above, for example [writhe](#writhe) and [jones_polynomial](#jones_polynomial); a braid gives a diagram through [braid_closure](#braid_closure).

### PdCode::from_oriented

**In plain words:** Builds a PD code when you already know the direction of each strand. You need it when your data has the role of each strand.

**Inputs:** `roles`: a list of 0 to 64 crossings. Each one has the labels of the strands that go in and out, over and under, and its sign.

**Result:** A checked PD code with its labels renumbered.

**It fails when:** The roles break a rule of the PD code, or they do not agree with each other.

**Method:** It checks the roles and renumbers the edges.

**More detail:** Each crossing is given by its four roles: incoming and outgoing under edge, incoming and outgoing over edge, and a sign. The edge ids may be any numbers from 1 to 255. The code gives each component its labels again, from 1 up, in the order of the smallest id, and then checks the planarity. This is the way to build a diagram when you know the orientation but not the PD labels.

**Sources:** algorithm; no outside work. Status: gap: no source named; the planarity test is the one of `PdCode::new`. Method record: `docs/methods/pd.md#pdcodefrom_oriented`.

**How it fits:** It is the oriented form of [PdCode::new](#pdcodenew). [braid_closure](#braid_closure) uses it to make the diagram of a braid.

### PdCode::switched

**In plain words:** Changes one crossing from over to under. You need it to see what happens when one crossing changes.

**Inputs:** `crossing`: the number of a crossing, counted from 0.

**Result:** A new PD code.

**It fails when:** `crossing` is not below the crossing count.

**Method:** It swaps the over and under strand at that crossing.

**More detail:** A crossing change turns the over strand into the under strand, and the sign of the crossing changes. This is the move that [unknots](https://en.wikipedia.org/wiki/Unknotting_problem) a knot when you apply it at the right places. Two changes at the same crossing give the first diagram again. The labels do not change.

**Sources:** definition; no outside work. Status: complete. Method record: `docs/methods/pd.md#pdcodeswitched`.

**How it fits:** [mirror](#mirror) applies it at every crossing. [homfly_polynomial](#homfly_polynomial) uses it inside its skein step. [PdCode::smoothed](#pdcodesmoothed) is the other move: it removes the crossing.

### PdCode::smoothed

**In plain words:** Removes one crossing by a cut and a reconnect along the direction of the string. You need it to simplify a diagram step by step.

**Inputs:** `crossing`: the number of a crossing, counted from 0.

**Result:** A new PD code and the count of extra circles with no crossing.

**It fails when:** `crossing` is not below the crossing count. The result is not a valid diagram.

**Method:** It joins the strands at the crossing so that they do not cross.

**More detail:** The smoothing follows the direction of the string. The incoming under edge joins the outgoing over edge, and the incoming over edge joins the outgoing under edge. The crossing is gone. The code gives the other crossings new labels. It also counts the extra circles that have no crossing, because the diagram alone cannot show them. When no crossing is left, the diagram is the unknot code and the count is the number of circles less one.

**Sources:** algorithm; freyd1985 (not read). Status: gap: source not read (read none, locator missing): freyd1985. Method record: `docs/methods/pd.md#pdcodesmoothed`.

**How it fits:** [remove_kinks](#remove_kinks) and [homfly_polynomial](#homfly_polynomial) use it. [PdCode::switched](#pdcodeswitched) is the other move. [seifert_circle_count](#seifert_circle_count) smooths all crossings at once.

### BraidWord::new

**In plain words:** Builds a braid word. You need it as the first step for the functions on braids.

**Inputs:** `strands`: the number of strands, from 2 to 16. `letters`: up to 64 whole numbers. Letter `k` means that strand `k` and strand `k+1` cross. The sign says in which way they cross. The size of each letter is from 1 to `strands` minus 1.

**Result:** A checked braid word.

**It fails when:** `strands` is outside 2 to 16. There are more than 64 letters. A letter is 0 or too large.

**Method:** It checks each rule and stores the word.

**More detail:** A [braid](https://en.wikipedia.org/wiki/Braid_group) on `n` strands has `n - 1` basic moves, the Artin generators `sigma_1` to `sigma_(n-1)`. Letter `i` means that the strands at positions `i` and `i + 1` cross, with a positive crossing. Letter `-i` is the inverse. Zero is not a letter. An empty list is the identity braid. A word with `strands` less than 2 or above 16 is refused.

**Sources:** definition; no outside work. Status: complete. Method record: `docs/methods/braid.md#braidwordnew`.

**How it fits:** Build the word here, then call [braid_closure](#braid_closure) to get a diagram, or use the braid functions: [handle_reduce](#handle_reduce), [braids_equal](#braids_equal), [sigma_compare](#sigma_compare), [burau_matrix](#burau_matrix) and [exponent_sum](#exponent_sum).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-knots/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

