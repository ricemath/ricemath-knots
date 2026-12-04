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
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'seifert_circle_count', pd);
