function [out, err] = is_plus_adequate(pd)
%IS_PLUS_ADEQUATE Test plus-adequacy of the diagram.
%   [out] = ricemath.knots.is_plus_adequate(pd)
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
[out, err] = ricemath_knots_result(2, nargout, 'is_plus_adequate', pd);
