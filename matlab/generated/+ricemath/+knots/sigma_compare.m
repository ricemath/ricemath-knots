function [out, err] = sigma_compare(a, b)
%SIGMA_COMPARE Dehornoy order as -1, 0, 1; at most `MAX_WORK_LETTERS` work letters.
%   [out] = ricemath.knots.sigma_compare(a, b)
%
%   Inputs:
%     a  braid, struct strands, letters.
%     b  braid, struct strands, letters.
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'sigma_compare', a, b);
