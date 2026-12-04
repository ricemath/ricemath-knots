function [out_lo, out_hi] = fox_coloring_count(pd, p)
%FOX_COLORING_COUNT Fox colourings modulo prime p below 2^16, split into low and high 64 bits; up to `MAX_CROSSINGS` crossings.
%   [out_lo, out_hi] = ricemath.knots.fox_coloring_count(pd, p)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row, labels 1..2n (no unit), n <= 64.
%     p  unsigned integer (no unit); an array broadcasts.
%
%   Outputs:
%     out_lo  unsigned integer, as double (exact below 2^53).
%     out_hi  unsigned integer, as double (exact below 2^53).
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out_lo, out_hi] = ricemath_knots_call('fox_coloring_count', pd, p);
