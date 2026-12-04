function [out] = is_fox_colorable(pd, n)
%IS_FOX_COLORABLE Call is_fox_colorable of the ricemath knots C library.
%   [out] = ricemath.knots.is_fox_colorable(pd, n)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row (no unit), n <= 64.
%     n  unsigned integer (no unit); an array broadcasts.
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('is_fox_colorable', pd, n);
