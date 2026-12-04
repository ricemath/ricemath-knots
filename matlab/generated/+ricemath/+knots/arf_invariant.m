function [out, err] = arf_invariant(pd)
%ARF_INVARIANT Arf invariant of a knot.
%   [out] = ricemath.knots.arf_invariant(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'arf_invariant', pd);
