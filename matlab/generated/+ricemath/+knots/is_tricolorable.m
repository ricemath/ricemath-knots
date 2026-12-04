function [out] = is_tricolorable(pd)
%IS_TRICOLORABLE Test nonconstant 3-colourability; up to `MAX_CROSSINGS` crossings.
%   [out] = ricemath.knots.is_tricolorable(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row, labels 1..2n (no unit), n <= 64.
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('is_tricolorable', pd);
