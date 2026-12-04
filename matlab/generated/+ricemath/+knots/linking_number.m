function [out, err] = linking_number(pd, i, j)
%LINKING_NUMBER The linking number of two components.
%   [out, err] = ricemath.knots.linking_number(pd, i, j)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%     i  zero-based index (no unit); arrays broadcast.
%     j  zero-based index (no unit); arrays broadcast.
%
%   Outputs:
%     out  integer, as double.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('linking_number', pd, i, j);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
