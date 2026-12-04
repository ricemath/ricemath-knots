function [out, err] = seifert_circle_count(pd)
%SEIFERT_CIRCLE_COUNT Count the Seifert circles.
%   [out, err] = ricemath.knots.seifert_circle_count(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  count, as double.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('seifert_circle_count', pd);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
