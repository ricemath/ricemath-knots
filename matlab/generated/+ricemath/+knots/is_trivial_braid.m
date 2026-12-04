function [out] = is_trivial_braid(b)
%IS_TRIVIAL_BRAID Test braid identity; at most `MAX_WORK_LETTERS` work letters.
%   [out] = ricemath.knots.is_trivial_braid(b)
%
%   Inputs:
%     b  braid: struct with strands (2..16) and letters (vector of +/-(1..strands-1), <= 64).
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('is_trivial_braid', b);
