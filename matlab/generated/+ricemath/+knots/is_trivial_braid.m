function [out, err] = is_trivial_braid(b)
%IS_TRIVIAL_BRAID Test braid identity; at most `MAX_WORK_LETTERS` work letters.
%   [out, err] = ricemath.knots.is_trivial_braid(b)
%
%   Inputs:
%     b  braid, struct strands, letters.
%
%   Outputs:
%     out  integer, as double.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('is_trivial_braid', b);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
