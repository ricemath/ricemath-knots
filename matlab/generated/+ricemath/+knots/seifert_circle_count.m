function [out] = seifert_circle_count(pd)
%SEIFERT_CIRCLE_COUNT Count the Seifert circles.
%   [out] = ricemath.knots.seifert_circle_count(pd)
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
[out] = ricemath_knots_call('seifert_circle_count', pd);
