function [out, err] = kauffman_bracket(pd)
%KAUFFMAN_BRACKET Kauffman bracket in A; up to `MAX_BRACKET_CROSSINGS` crossings.
%   [out, err] = ricemath.knots.kauffman_bracket(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  struct low, len, coeffs.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('kauffman_bracket', pd);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
