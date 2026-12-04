function [out, err] = exponent_sum(b)
%EXPONENT_SUM Sum the braid exponents.
%   [out, err] = ricemath.knots.exponent_sum(b)
%
%   Inputs:
%     b  braid, struct strands, letters.
%
%   Outputs:
%     out  integer, as double.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('exponent_sum', b);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
