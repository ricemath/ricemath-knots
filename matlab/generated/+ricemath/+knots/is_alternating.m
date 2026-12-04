function [out] = is_alternating(pd)
%IS_ALTERNATING Test whether the diagram is alternating.
%   [out] = ricemath.knots.is_alternating(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row (no unit), n <= 64.
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('is_alternating', pd);
