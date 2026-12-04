function [out, err] = is_plus_adequate(pd)
%IS_PLUS_ADEQUATE Test plus-adequacy of the diagram.
%   [out] = ricemath.knots.is_plus_adequate(pd)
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
[out, err] = ricemath_knots_result(2, nargout, 'is_plus_adequate', pd);
