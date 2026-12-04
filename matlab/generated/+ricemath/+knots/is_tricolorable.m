function [out, err] = is_tricolorable(pd)
%IS_TRICOLORABLE Test nonconstant 3-colourability; up to `MAX_CROSSINGS` crossings.
%   [out] = ricemath.knots.is_tricolorable(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'is_tricolorable', pd);
