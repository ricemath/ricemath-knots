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
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'is_alternating', pd);
