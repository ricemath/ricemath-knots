function [out_lo, out_hi, err] = fox_coloring_count(pd, p)
%FOX_COLORING_COUNT Fox colourings modulo prime p below 2^16, split into low and high 64 bits; up to `MAX_CROSSINGS` crossings.
%   [out_lo, out_hi, err] = ricemath.knots.fox_coloring_count(pd, p)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%     p  unsigned integer (no unit); arrays broadcast.
%
%   Outputs:
%     out_lo  unsigned integer, as double.
%     out_hi  unsigned integer, as double.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out_lo, out_hi, err] = ricemath_knots_call('fox_coloring_count', pd, p);
if nargout < 3 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
