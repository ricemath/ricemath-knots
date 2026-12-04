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
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'kink_count', pd);
