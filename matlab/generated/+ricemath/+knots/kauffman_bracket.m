function [out, err] = kauffman_bracket(pd)
%KAUFFMAN_BRACKET Kauffman bracket in A; up to `MAX_BRACKET_CROSSINGS` crossings.
%   [out] = ricemath.knots.kauffman_bracket(pd)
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
[out, err] = ricemath_knots_result(2, nargout, 'kauffman_bracket', pd);
