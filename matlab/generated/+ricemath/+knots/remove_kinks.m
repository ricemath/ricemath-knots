function [out, out_circles, err] = remove_kinks(pd)
%REMOVE_KINKS Call remove_kinks of the ricemath knots C library.
%   [out, out_circles, err] = ricemath.knots.remove_kinks(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  struct count, crossings, signs.
%     out_circles  count, as double.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, out_circles, err] = ricemath_knots_call('remove_kinks', pd);
if nargout < 3 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
