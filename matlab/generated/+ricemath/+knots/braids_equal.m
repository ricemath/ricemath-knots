function [out] = braids_equal(a, b)
%BRAIDS_EQUAL Test braid equality; at most `MAX_WORK_LETTERS` work letters.
%   [out] = ricemath.knots.braids_equal(a, b)
%
%   Inputs:
%     a  braid: struct with strands (2..16) and letters (+/-(1..strands-1)).
%     b  braid: struct with strands (2..16) and letters (+/-(1..strands-1)).
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('braids_equal', a, b);
