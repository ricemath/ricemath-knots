function [out] = handle_reduce(b)
%HANDLE_REDUCE Handle-reduced braid; at most `MAX_WORK_LETTERS` work letters and `MAX_LETTERS` output letters.
%   [out] = ricemath.knots.handle_reduce(b)
%
%   Inputs:
%     b  braid: struct with strands (2..16) and letters (vector of +/-(1..strands-1), <= 64).
%
%   Outputs:
%     out  struct strands, len, letters (len-by-1).
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('handle_reduce', b);
