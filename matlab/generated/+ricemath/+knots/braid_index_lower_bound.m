function [out, err] = braid_index_lower_bound(pd)
%BRAID_INDEX_LOWER_BOUND Lower bound of the braid index; up to `MAX_HOMFLY_CROSSINGS` crossings.
%   [out] = ricemath.knots.braid_index_lower_bound(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  count, as double.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'braid_index_lower_bound', pd);
