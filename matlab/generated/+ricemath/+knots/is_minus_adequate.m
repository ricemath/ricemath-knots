function [out, err] = is_minus_adequate(pd)
%IS_MINUS_ADEQUATE Test minus-adequacy of the diagram.
%   [out] = ricemath.knots.is_minus_adequate(pd)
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
[out, err] = ricemath_knots_result(2, nargout, 'is_minus_adequate', pd);
