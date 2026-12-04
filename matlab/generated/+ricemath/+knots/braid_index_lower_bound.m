function [out] = braid_index_lower_bound(pd)
%BRAID_INDEX_LOWER_BOUND Lower bound of the braid index; up to `MAX_HOMFLY_CROSSINGS` crossings.
%   [out] = ricemath.knots.braid_index_lower_bound(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row (no unit), n <= 64.
%
%   Outputs:
%     out  count, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('braid_index_lower_bound', pd);
