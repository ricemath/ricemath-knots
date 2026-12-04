function [out, err] = is_tricolorable(pd)
%IS_TRICOLORABLE Test nonconstant 3-colourability; up to `MAX_CROSSINGS` crossings.
%   [out, err] = ricemath.knots.is_tricolorable(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  integer, as double.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('is_tricolorable', pd);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
