function [out] = is_minus_adequate(pd)
%IS_MINUS_ADEQUATE Test minus-adequacy of the diagram.
%   [out] = ricemath.knots.is_minus_adequate(pd)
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
[out] = ricemath_knots_call('is_minus_adequate', pd);
