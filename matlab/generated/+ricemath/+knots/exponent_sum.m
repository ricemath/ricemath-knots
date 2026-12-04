function [out, err] = exponent_sum(b)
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
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'exponent_sum', b);
