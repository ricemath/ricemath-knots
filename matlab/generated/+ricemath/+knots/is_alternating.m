function [out, err] = is_alternating(pd)
%IS_ALTERNATING Test whether the diagram is alternating.
%   [out] = ricemath.knots.is_alternating(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'is_alternating', pd);
