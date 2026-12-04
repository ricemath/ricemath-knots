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
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'linking_number', pd, i, j);
