function [out] = handle_reduce(b)
%HANDLE_REDUCE Handle-reduced braid; at most `MAX_WORK_LETTERS` work letters and `MAX_LETTERS` output letters.
%   [out] = ricemath.knots.handle_reduce(b)
%
%   Inputs:
%     b  braid: struct with strands (2..16) and letters (+/-(1..strands-1)).
%
%   Outputs:
%     out  struct strands, len, letters.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('handle_reduce', b);
