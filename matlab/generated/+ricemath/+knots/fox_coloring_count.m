function [out_lo, out_hi, err] = fox_coloring_count(pd, p)
%FOX_COLORING_COUNT Fox colourings modulo prime p below 2^16, split into low and high 64 bits; up to `MAX_CROSSINGS` crossings.
%   [out_lo, out_hi] = ricemath.knots.fox_coloring_count(pd, p)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%     p  unsigned integer (no unit); arrays broadcast.
%
%   Outputs:
%     out_lo  unsigned integer, as double.
%     out_hi  unsigned integer, as double.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out_lo, out_hi, err] = ricemath_knots_result(3, nargout, 'fox_coloring_count', pd, p);
