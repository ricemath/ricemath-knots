function [out] = jones_polynomial(pd)
%JONES_POLYNOMIAL Jones polynomial in t^(1/2); up to `MAX_BRACKET_CROSSINGS` crossings.
%   [out] = ricemath.knots.jones_polynomial(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row (no unit), n <= 64.
%
%   Outputs:
%     out  struct low, len, coeffs.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('jones_polynomial', pd);
