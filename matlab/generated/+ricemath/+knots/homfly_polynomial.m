function [out] = homfly_polynomial(pd)
%HOMFLY_POLYNOMIAL HOMFLY-PT polynomial in v and z; up to `MAX_HOMFLY_CROSSINGS` crossings.
%   [out] = ricemath.knots.homfly_polynomial(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row (no unit), n <= 64.
%
%   Outputs:
%     out  struct coeffs, 64-by-32.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('homfly_polynomial', pd);
