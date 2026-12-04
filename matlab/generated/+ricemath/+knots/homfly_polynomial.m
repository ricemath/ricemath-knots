function [out] = homfly_polynomial(pd)
%HOMFLY_POLYNOMIAL HOMFLY-PT polynomial in v and z; up to `MAX_HOMFLY_CROSSINGS` crossings.
%   [out] = ricemath.knots.homfly_polynomial(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row, labels 1..2n (no unit), n <= 64.
%
%   Outputs:
%     out  struct coeffs, 64-by-32; coeffs(a+33, b+13) is the coefficient of v^a z^b.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('homfly_polynomial', pd);
