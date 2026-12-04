function [out, err] = homfly_polynomial(pd)
%HOMFLY_POLYNOMIAL HOMFLY-PT polynomial in v and z; up to `MAX_HOMFLY_CROSSINGS` crossings.
%   [out, err] = ricemath.knots.homfly_polynomial(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  struct coeffs, 64-by-32.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('homfly_polynomial', pd);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
