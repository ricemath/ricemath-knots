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
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'is_fox_colorable', pd, n);
