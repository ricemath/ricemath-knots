# Knot and braid how-to guides

Find Rust functions for exact knot and braid invariants, polynomial coefficients, Fox colourings and diagram operations from a planar diagram (PD) code or Artin braid word.

## What you can compute

The pages follow the task groups and order in the [README](../../README.md). All groups have a guide page. Quantities are dimensionless.

- [Count components, writhe and linking numbers](component-count-writhe-and-linking-number.md): Count components and compute signed crossing sums and pairwise linking numbers from a PD code.
- [Compute the Kauffman bracket and Jones polynomial](kauffman-bracket-and-jones-polynomial.md): Use the Kauffman state sum and writhe normalization for knot or link polynomials.
- [Compute Alexander and Conway polynomials and the knot determinant](alexander-conway-polynomials-and-knot-determinant.md): Compute normalized one-variable knot invariants and `|Delta(-1)|`.
- [Compute the HOMFLY-PT polynomial](homfly-pt-polynomial.md): Compute the two-variable knot or link polynomial by descending skein recursion.
- [Solve the braid word problem and compare Dehornoy order](braid-word-problem-and-dehornoy-order.md): Reduce and compare Artin braid words, test identity and form braid closures.
- [Count Fox colourings and test tricolourability](fox-colourings-and-tricolourability.md): Count colourings modulo a prime and test for a nonconstant 3-colouring.
- [Mirror a diagram, count Seifert circles and test alternation](mirror-seifert-circles-and-alternating-diagrams.md): Change every crossing, count oriented smoothing circles and inspect under/over alternation.

## Which function do I need?

| Question or synonym | Public function | Guide |
|---|---|---|
| How many link components? Knot or link? | `component_count` | [Components](component-count-writhe-and-linking-number.md) |
| Signed crossing sum, writhe, pairwise linking number? | `writhe`, `linking_number` | [Writhe and linking](component-count-writhe-and-linking-number.md) |
| Jones invariant V(t), bracket polynomial, Kauffman state sum? | `jones_polynomial`, `kauffman_bracket` | [Jones and bracket](kauffman-bracket-and-jones-polynomial.md) |
| All-A or all-B state circles, plus- or minus-adequate diagram? | `all_a_state_circles`, `all_b_state_circles`, `is_plus_adequate`, `is_minus_adequate` | [Jones and bracket](kauffman-bracket-and-jones-polynomial.md) |
| Alexander Delta(t), Conway nabla(z), knot determinant? | `alexander_polynomial`, `conway_polynomial`, `knot_determinant` | [Alexander, Conway and determinant](alexander-conway-polynomials-and-knot-determinant.md) |
| Arf invariant of a knot? | `arf_invariant` | [Alexander, Conway and determinant](alexander-conway-polynomials-and-knot-determinant.md) |
| HOMFLY, HOMFLY-PT, two-variable P(v, z), skein polynomial? | `homfly_polynomial` | [HOMFLY-PT](homfly-pt-polynomial.md) |
| Lower bound of the braid index from HOMFLY-PT? | `braid_index_lower_bound` | [HOMFLY-PT](homfly-pt-polynomial.md) |
| Same braid group element, braid word problem, identity braid? | `braids_equal`, `is_trivial_braid` | [Braid equality](braid-word-problem-and-dehornoy-order.md) |
| Handle reduction, reduced braid word, Dehornoy order? | `handle_reduce`, `sigma_compare` | [Reduce and order braids](braid-word-problem-and-dehornoy-order.md) |
| Close an Artin braid, braid exponent sum? | `braid_closure`, `exponent_sum` | [Braid closures](braid-word-problem-and-dehornoy-order.md) |
| Burau matrix, Burau representation of a braid? | `burau_matrix` | [Braid equality](braid-word-problem-and-dehornoy-order.md) |
| Fox coloring count, p-colourings modulo a prime, tricolorability? | `fox_coloring_count`, `is_tricolorable` | [Fox colourings](fox-colourings-and-tricolourability.md) |
| Fox colourings modulo any `n`, nonconstant `n`-colouring? | `fox_coloring_count_mod`, `is_fox_colorable` | [Fox colourings](fox-colourings-and-tricolourability.md) |
| Mirror image, change every crossing? | `mirror` | [Mirror diagrams](mirror-seifert-circles-and-alternating-diagrams.md) |
| Reidemeister I kinks, kink count, remove kinks? | `kink_count`, `remove_kinks` | [Mirror diagrams](mirror-seifert-circles-and-alternating-diagrams.md) |
| Oriented smoothing, Seifert circle count? | `seifert_circle_count` | [Seifert circles](mirror-seifert-circles-and-alternating-diagrams.md) |
| Alternating diagram, alternate under/over passes? | `is_alternating` | [Diagram alternation](mirror-seifert-circles-and-alternating-diagrams.md) |

For PD labels, braid letter conventions and errors, start with [README input checks](../../README.md#check-inputs-and-handle-errors). For exact validation counts, see the [validation report](../validation-report.json).
