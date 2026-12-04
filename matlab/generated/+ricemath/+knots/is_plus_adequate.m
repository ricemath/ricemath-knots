function [out] = is_plus_adequate(pd)
%IS_PLUS_ADEQUATE Test plus-adequacy of the diagram.
%   [out] = ricemath.knots.is_plus_adequate(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row (no unit), n <= 64.
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('is_plus_adequate', pd);
