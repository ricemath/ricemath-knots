function [out, err] = homfly_polynomial(pd)
%HOMFLY_POLYNOMIAL HOMFLY-PT polynomial in v and z; up to `MAX_HOMFLY_CROSSINGS` crossings.
%   [out] = ricemath.knots.homfly_polynomial(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  struct coeffs, 64-by-32.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'homfly_polynomial', pd);
