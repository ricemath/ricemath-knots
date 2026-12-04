function [out, out_circles] = remove_kinks(pd)
%REMOVE_KINKS Call remove_kinks of the ricemath knots C library.
%   [out, out_circles] = ricemath.knots.remove_kinks(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row (no unit), n <= 64.
%
%   Outputs:
%     out  struct count, crossings, signs.
%     out_circles  count, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, out_circles] = ricemath_knots_call('remove_kinks', pd);
