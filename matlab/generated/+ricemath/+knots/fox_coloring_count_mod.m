function [out_lo, out_hi, err] = fox_coloring_count_mod(pd, n)
%FOX_COLORING_COUNT_MOD Call fox_coloring_count_mod of the ricemath knots C library.
%   [out_lo, out_hi] = ricemath.knots.fox_coloring_count_mod(pd, n)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%     n  unsigned integer (no unit); arrays broadcast.
%
%   Outputs:
%     out_lo  unsigned integer, as double.
%     out_hi  unsigned integer, as double.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out_lo, out_hi, err] = ricemath_knots_result(3, nargout, 'fox_coloring_count_mod', pd, n);
