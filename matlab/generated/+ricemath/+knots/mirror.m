function [out] = mirror(pd)
%MIRROR Mirror the diagram.
%   [out] = ricemath.knots.mirror(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row (no unit), n <= 64.
%
%   Outputs:
%     out  struct count, crossings, signs.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('mirror', pd);
