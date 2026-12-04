function [out] = jones_polynomial(pd)
%JONES_POLYNOMIAL Jones polynomial in t^(1/2); up to `MAX_BRACKET_CROSSINGS` crossings.
%   [out] = ricemath.knots.jones_polynomial(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row, labels 1..2n (no unit), n <= 64.
%
%   Outputs:
%     out  struct low, len, coeffs; coeffs(k) is the coefficient of t^(low+k-1).
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('jones_polynomial', pd);
