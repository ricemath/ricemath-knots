function [out, err] = is_trivial_braid(b)
%IS_TRIVIAL_BRAID Test braid identity; at most `MAX_WORK_LETTERS` work letters.
%   [out] = ricemath.knots.is_trivial_braid(b)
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
[out, err] = ricemath_knots_result(2, nargout, 'is_trivial_braid', b);
