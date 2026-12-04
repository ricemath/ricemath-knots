function [out, err] = arf_invariant(pd)
%ARF_INVARIANT Arf invariant of a knot.
%   [out, err] = ricemath.knots.arf_invariant(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  integer, as double.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('arf_invariant', pd);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
