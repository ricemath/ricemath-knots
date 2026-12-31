# ricemath-knots

**Languages:** [Rust](https://github.com/ricemath/ricemath-knots/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-knots/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-knots/blob/main/python/README.md <<cut 1219 chars by kit>>

## In plain words

This library tells you facts about [knots](https://en.wikipedia.org/wiki/Knot_theory) and [braids](https://en.wikipedia.org/wiki/Braid_group). You give it a flat drawing of a knot as a list of crossings, and it gives back exact whole number <<cut 94 chars by kit>>

**What you can do with it:**

Each function `name` uses the input types shown in its signature. For functions with real inputs, `name` takes `f64`, `name_f32` takes `f32` and rounds the result one time, `name_u` takes measured numbers, and `name_ratio` takes integers an <<cut 563 chars by kit>>

- Count the separate loops of a drawing and its twist: [component_count](#component_count), [writhe](#writhe) and [linking_number](#linking_number).
- Turn a braid into the drawing of its closed loop with [braid_closure](#braid_closure), then ask the questions below about it.
- Tell two knots apart with a knot [invariant](https://en.wikipedia.org/wiki/Knot_invariant): [alexander_polynomial](#alexander_polynomial), [jones_polynomial](#jones_polynomial), [homfly_polynomial](#homfly_polynomial) or [knot_determinant <<cut 21 chars by kit>>
- Prove that a loop is really knotted, with the colouring tests [is_tricolorable](#is_tricolorable) and [fox_coloring_count](#fox_coloring_count).
- Check if two <abbr title="A list of numbers. Each number says which two neighbouring strands cross, and in which way.">braid words</abbr> give the same braid, and sort braids: [braids_equal](#braids_equal), [handle_reduce](#handle_reduce) <<cut 37 chars by kit>>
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
- [Braid groups](https://en.wikipedia.org/wiki/Braid_group): strands that go up and cross, with the [Dehornoy order](https://en.wikipedia.org/wiki/Dehornoy_order) and the [Burau representation](https://en.wikipedia.org/wiki/Burau_representa <<cut 6 chars by kit>>
- [Fox colourings](https://en.wikipedia.org/wiki/Fox_n-coloring): numbers on the arcs of a drawing that obey one rule at each crossing.
- [Seifert circles](https://en.wikipedia.org/wiki/Seifert_surface) and the [writhe](https://en.wikipedia.org/wiki/Writhe): what you read from the direction and the signs of the crossings.
- [Reidemeister moves](https://en.wikipedia.org/wiki/Reidemeister_move) and [alternating knots](https://en.wikipedia.org/wiki/Alternating_knot): the moves that change a drawing and not the knot, and the knots with an over-under-over-under d <<cut 7 chars by kit>>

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
- **Fox colouring:** a way to give each arc a number modulo n, so that a rule holds at each crossing ([Fox n-coloring](https://en.wikipedia.org/wiki/Fox_n-coloring)). The rule is: twice the over arc equals the sum of the two under arcs, mod <<cut 6 chars by kit>>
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

![A map of the functions. A braid word goes through braid_closure to a PD code. A PD code can also come from PdCode::new or PdCode::from_oriented. The PD code feeds the groups: facts, polynomial invariants, tests and changes, and Fox colour <<cut 92 chars by kit>>

- **Make the input.** Use [PdCode::new](#pdcodenew) when you have crossing lists, and [PdCode::from_oriented](#pdcodefrom_oriented) when you know the direction of each strand. Use [BraidWord::new](#braidwordnew) and then [braid_closure](#br <<cut 35 chars by kit>>
- **Facts about a diagram** ([component_count](#component_count), [writhe](#writhe), [linking_number](#linking_number), [seifert_circle_count](#seifert_circle_count)). Quick to compute. Cal
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 55078 bytes)
