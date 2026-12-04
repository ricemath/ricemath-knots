function [out, err] = jones_polynomial(pd)
%JONES_POLYNOMIAL Jones polynomial in t^(1/2); up to `MAX_BRACKET_CROSSINGS` crossings.
%   [out] = ricemath.knots.jones_polynomial(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  struct low, len, coeffs.
%
%   Errors:
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'jones_polynomial', pd);
