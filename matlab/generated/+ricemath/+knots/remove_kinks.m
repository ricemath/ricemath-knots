function [out, out_circles] = remove_kinks(pd)
%REMOVE_KINKS Call remove_kinks of the ricemath knots C library.
%   [out, out_circles] = ricemath.knots.remove_kinks(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row, labels 1..2n (no unit), n <= 64.
%
%   Outputs:
%     out  struct count, crossings (count-by-4), signs (count-by-1).
%     out_circles  count, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, out_circles] = ricemath_knots_call('remove_kinks', pd);
