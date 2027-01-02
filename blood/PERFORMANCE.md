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

## Speed stage (task 7C)

Environment: compiler `blood 0.0.25`, Linux x86_64 (no host name). Every call ran with
`BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`, `ulimit -v 8388608` and `nice -n 10`. Line samples were not
available (perf_event_paranoid is 4), so `blood profile --lines` was not run.

How to repeat: copy the unchanged `blood/` to a work folder, then in `blood/bench/` run
`blood bench --samples 10 --min-ms 20 --warmup-ms 20 --save before1` (and `before2`), change one thing in a
second copy, copy the `.blood/bench/` folder over, run the same line with `--save after1`, `after2`,
and `blood bench ... --compare before1`. The saved files stay out of git.
Two runs per version, same computer, reduced sample settings (the default settings took over 9 minutes).

### Table (median ns/iter, two runs each: before / after)

The tested code is the library with trial 1 below (see "Tried, no gain"). It is not kept, so the after
column is the same code as before and shows the noise of the tool. Ranges are given where the two runs
differ by more than 10 %.

| benchmark | before | after |
|---|---|---|
| alexander_polynomial | 9886-9918 | 9928-9939 |
| arf_invariant | 10556-10590 | 10635-10687 |
| conway_polynomial | 10570-10605 | 10638-10639 |
| knot_determinant | 9989-9992 | 10076-10078 |
| is_tricolorable | 6056-6370 | 6017-6054 |
| fox_coloring_count | 6035-6037 | 6038-6107 |
| is_fox_colorable | 3751-3772 | 3725-3729 |
| fox_coloring_count_mod | 3866-3906 | 3756-3769 |
| braid_index_lower_bound | 2789-2791 | 2750-2782 |
| jones_polynomial | 1836-1882 | 1843-1860 |
| homfly_polynomial | 1727-1736 | 1724-1728 |
| kauffman_bracket | 1693-1789 | 1710-1712 |
| all other benchmarks | each under 800 ns; runs differ by noise only (for example is_plus_adequate 409-767 before, 396-399 after, a first-run outlier) | same |

### Tried, no gain

1. `alex_determinant`: skip the row update when the elimination factor is zero. Result modulo P is the
   same. `blood test` 90 of 90 passed. Alexander-family benchmarks: 9917/9886 ns before, 9928/9939 ns after
   (alexander_polynomial), inside the noise (under 1 %). Reverted, no code kept.

### Result

The measurement shows no function that a change makes faster. Change 1 of the idiom stage
(`alex_determinant` takes `mut m`) stays. No public signature changed in this task, so no user page,
README, example or check changed. Slowdown for clearer code: none. `blood bench --compare` reports
CHECKSUM_MISMATCH for LaurentPoly_evaluate and fox_coloring_count_mod when the run settings differ from the
saved run, because the checksum sums over the iteration count; it is not a change of a result.

Modules this task did not change: all modules under blood/knots/. Benchmark omissions stay as listed above
(the 37 benchmarks cover all computing functions; no function was cut by a cap).
