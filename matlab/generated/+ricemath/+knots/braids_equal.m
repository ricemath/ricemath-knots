function [out, err] = braids_equal(a, b)
%BRAIDS_EQUAL Test braid equality; at most `MAX_WORK_LETTERS` work letters.
%   [out] = ricemath.knots.braids_equal(a, b)
%
%   Inputs:
%     a  braid, struct strands, letters.
%     b  braid, struct strands, letters.
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'braids_equal', a, b);
