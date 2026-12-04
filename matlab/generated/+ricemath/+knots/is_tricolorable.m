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
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'is_tricolorable', pd);
