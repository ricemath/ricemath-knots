function [out] = mirror(pd)
%MIRROR Mirror the diagram.
%   [out] = ricemath.knots.mirror(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row, labels 1..2n (no unit), n <= 64.
%
%   Outputs:
%     out  struct count, crossings (count-by-4), signs (count-by-1).
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('mirror', pd);
