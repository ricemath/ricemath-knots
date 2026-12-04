function [out] = kink_count(pd)
%KINK_COUNT Count the Reidemeister I kinks.
%   [out] = ricemath.knots.kink_count(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row (no unit), n <= 64.
%
%   Outputs:
%     out  count, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('kink_count', pd);
