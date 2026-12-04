function [out, err] = linking_number(pd, i, j)
%LINKING_NUMBER The linking number of two components.
%   [out] = ricemath.knots.linking_number(pd, i, j)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%     i  zero-based index (no unit); arrays broadcast.
%     j  zero-based index (no unit); arrays broadcast.
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'linking_number', pd, i, j);
