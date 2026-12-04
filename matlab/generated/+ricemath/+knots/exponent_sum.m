function [out] = exponent_sum(b)
%EXPONENT_SUM Sum the braid exponents.
%   [out] = ricemath.knots.exponent_sum(b)
%
%   Inputs:
%     b  braid, struct strands, letters.
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('exponent_sum', b);
