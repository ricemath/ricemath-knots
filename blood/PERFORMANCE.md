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

## Idiom stage (effects and ownership)

Environment: compiler `blood 0.0.25`, Linux x86_64 (no host name). Every call ran with
`BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`, `ulimit -v 8388608` and `nice -n 10`.

Review of the library against `blood guide effects`, `ownership`, `style`, `naming`: the functions that
can fail already use `fails { Error }` with `?` and `fail`; no hand-made status value was found.
The only `.clone()` of a parameter in the library code was in `alex_determinant` (private).

Change 1 (ownership): `alex_determinant` takes `mut m: Vec<Wide>` instead of a read parameter plus
`matrix.clone()`. The only caller in `alexander.blood` does not use the matrix afterwards; the three
tests pass it with `mut`. This removes one copy of a matrix of MINOR squared values per Alexander
polynomial. Effect on time: not separated from noise (the baseline run of `blood bench --save before`
took over 9 minutes of CPU on this computer, so no second pair of full runs fitted in the session).
`blood test`: 90 of 90 passed after the change. No public signature changed.

Not done: a full `blood bench --compare before` pair, and the replay of the Rust table; no numbers are
claimed for them. Line samples were not available (perf_event_paranoid is 4). The two `.clone()` calls
in `error.blood` copy borrowed `str` into owned enum fields and stay. Unsuccessful trials: none.
Untouched modules: all others (no non-conforming code was found in them).

### One run of `blood bench --save before` (median ns/iter)

One run only (9 min 34 s wall time; the run was started before change 1 and the edit was made while it
ran, so it is not proven to be the unchanged code). Other work ran on the same computer at the same time,
so treat the values as rough, not as a baseline with a range. Slowest: arf_invariant 37399,
conway_polynomial 20410, alexander_polynomial 19142, knot_determinant 18777 (p95 24318),
is_tricolorable 10521, fox_coloring_count 7426, is_fox_colorable 7010, braid_index_lower_bound 5593,
homfly_polynomial 5573, fox_coloring_count_mod 5520. All other functions are under 5000 ns.
The Alexander-family functions (arf, conway, alexander, determinant) use `alex_determinant`, so they
are the right place to look for the effect of change 1. No `--compare` run was made.
