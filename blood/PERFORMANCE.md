# Performance of the Blood port (developer page)

This page is for the developers of the library. It holds no state of the factory.

## Benchmarks

`blood/bench/` (package `bench`, not published) has 37 functions `bench_NAME(mut b: std.perf.Bencher) -> u64`.
Each one calls one public function of the library on a fixed input taken from the cases of
`examples/blood_table.rs` (the trefoil, a two-kink diagram, a two-component link, the braid word
`[1, -2, 1, -2]` on 3 strands). The result goes into the return value, so it stays alive.
The gate compiles the package with `blood check`. It runs no benchmark and compares no time,
because time differs between computers.

Run by hand: `blood bench --save before`, change one thing, then `blood bench --compare before`.

## Covered functions

All diagram, braid and polynomial functions that compute a result:
alexander_polynomial, conway_polynomial, knot_determinant, arf_invariant, kauffman_bracket,
jones_polynomial, all_a_state_circles, all_b_state_circles, is_plus_adequate, is_minus_adequate,
fox_coloring_count, is_tricolorable, fox_coloring_count_mod, is_fox_colorable, component_count,
writhe, linking_number, homfly_polynomial, braid_index_lower_bound, mirror, seifert_circle_count,
is_alternating, kink_count, remove_kinks, PdCode.new, PdCode.switched, PdCode.smoothed,
braid_closure, exponent_sum, handle_reduce, is_trivial_braid, braids_equal, sigma_compare,
BraidWord.new, BraidWord.inverse, LaurentPoly.checked_mul, LaurentPoly.evaluate.

## Omissions

Not benchmarked, because they are accessors, constructors or small helpers and not a computation
of interest: burau_matrix (needs a caller buffer of strands squared polynomials),
PdCode.unknot, PdCode.from_oriented, PdCode.crossings, crossing_count, edge_count, component_count
(method), component_of, next_edge, roles, sign, Roles.tuple, Roles.switched, BraidWord.strands,
letters, len, is_empty, LaurentPoly.zero, one, monomial, from_coefficients, is_zero, low_exponent,
high_exponent, coefficients, coefficient, checked_add, checked_sub, checked_scale, shifted,
Poly2.zero, one, add_term, checked_add, coefficient, is_zero, v_range, z_range, Count128.text,
Int128.text, Error.message.

## Measurements

Line samples were not available on the computers of this work (the kernel setting
perf_event_paranoid is 4), so `blood profile --lines` was not run. No change of the library
was made in this task: the benchmarks measure the original port.
