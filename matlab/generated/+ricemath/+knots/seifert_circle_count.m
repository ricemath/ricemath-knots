function [out, err] = seifert_circle_count(pd)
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
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'seifert_circle_count', pd);
