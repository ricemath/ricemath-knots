function [out, err] = braid_index_lower_bound(pd)
%BRAID_INDEX_LOWER_BOUND Lower bound of the braid index; up to `MAX_HOMFLY_CROSSINGS` crossings.
%   [out, err] = ricemath.knots.braid_index_lower_bound(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  count, as double.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('braid_index_lower_bound', pd);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
