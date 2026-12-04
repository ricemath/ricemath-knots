function [out] = alexander_polynomial(pd)
%ALEXANDER_POLYNOMIAL Alexander polynomial in t; knots up to `MAX_ALEXANDER_CROSSINGS` crossings.
%   [out] = ricemath.knots.alexander_polynomial(pd)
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
[out] = ricemath_knots_call('alexander_polynomial', pd);
