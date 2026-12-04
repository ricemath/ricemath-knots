function [out, err] = kink_count(pd)
%KINK_COUNT Count the Reidemeister I kinks.
%   [out] = ricemath.knots.kink_count(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  count, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'kink_count', pd);
