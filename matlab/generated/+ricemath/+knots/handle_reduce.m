function [out, err] = handle_reduce(b)
%HANDLE_REDUCE Handle-reduced braid; at most `MAX_WORK_LETTERS` work letters and `MAX_LETTERS` output letters.
%   [out] = ricemath.knots.handle_reduce(b)
%
%   Inputs:
%     b  braid, struct strands, letters.
%
%   Outputs:
%     out  struct strands, len, letters.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'handle_reduce', b);
