function [out] = arf_invariant(pd)
%ARF_INVARIANT Arf invariant of a knot.
%   [out] = ricemath.knots.arf_invariant(pd)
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
[out] = ricemath_knots_call('arf_invariant', pd);
