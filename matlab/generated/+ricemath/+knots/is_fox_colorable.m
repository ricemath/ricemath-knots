function [out, err] = is_fox_colorable(pd, n)
%IS_FOX_COLORABLE Call is_fox_colorable of the ricemath knots C library.
%   [out] = ricemath.knots.is_fox_colorable(pd, n)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%     n  unsigned integer (no unit); arrays broadcast.
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'is_fox_colorable', pd, n);
