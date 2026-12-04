function [out] = knot_determinant(pd)
%KNOT_DETERMINANT Knot determinant; knots up to `MAX_ALEXANDER_CROSSINGS` crossings.
%   [out] = ricemath.knots.knot_determinant(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row, labels 1..2n (no unit), n <= 64.
%
%   Outputs:
%     out  unsigned integer, as double (exact below 2^53).
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('knot_determinant', pd);
