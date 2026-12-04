function [out, err] = writhe(pd)
%WRITHE The writhe: the sum of the crossing signs.
%   [out] = ricemath.knots.writhe(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'writhe', pd);
