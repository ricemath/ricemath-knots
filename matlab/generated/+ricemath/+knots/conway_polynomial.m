function [out, err] = conway_polynomial(pd)
%CONWAY_POLYNOMIAL Conway polynomial in z; knots up to `MAX_ALEXANDER_CROSSINGS` crossings.
%   [out] = ricemath.knots.conway_polynomial(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  struct low, len, coeffs.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'conway_polynomial', pd);
