function [out] = kauffman_bracket(pd)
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
%     ricemath:knots:<kind> with the detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('kauffman_bracket', pd);
