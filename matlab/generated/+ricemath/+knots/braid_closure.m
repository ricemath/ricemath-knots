function [out] = braid_closure(b)
%BRAID_CLOSURE Close the braid.
%   [out] = ricemath.knots.braid_closure(b)
%
%   Inputs:
%     b  braid: struct with strands (2..16) and letters (vector of +/-(1..strands-1), <= 64).
%
%   Outputs:
%     out  struct count, crossings (count-by-4), signs (count-by-1).
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('braid_closure', b);
