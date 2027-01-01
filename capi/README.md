# C library

The allocation-free C99 interface computes exact knot and braid invariants.
See the [C API guide](../docs/c-api.md) for declarations, pointer rules, error
details, examples, and linking instructions.

## Number types

All 31 invariant functions in the [number-form index](../docs/number-forms.tsv)
have the reason `no real number`. They take integers, diagrams, or braids and
return exact integers or polynomials. All `f32`, `ratio`, and `integer` form
columns are `-`, so none has an `_f32`, `_ratio`, or `_i64` form. The version
and error helpers also have no real parameters. The generator checks these
exclusions against the C declarations.

For example, `rm_knots_writhe` with an empty diagram writes `0` and returns
status `0`. Polynomial coefficients use `int64_t`: `9007199254740993` (2^53 + 1)
is exact in this type. C can silently convert an `int64_t` to `double`, losing
precision above 2^53; keep these coefficients as integers. Every `int32_t`
converts to `int64_t` without loss.

No function accepts a real parameter, so there is no call for a float, a ratio
with denominator zero, or an integer-to-ratio form. There are no examples or
outputs for these absent forms. Reserved `double` fields in error details do
not change this rule. See the guide for the fixed-array struct layouts.
