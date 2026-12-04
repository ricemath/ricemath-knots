function [out, err] = knot_determinant(pd)
%KNOT_DETERMINANT Knot determinant; knots up to `MAX_ALEXANDER_CROSSINGS` crossings.
%   [out] = ricemath.knots.knot_determinant(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  unsigned integer, as double.
%
%   Errors:
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'knot_determinant', pd);
