function [out, err] = handle_reduce(b)
%HANDLE_REDUCE Handle-reduced braid; at most `MAX_WORK_LETTERS` work letters and `MAX_LETTERS` output letters.
%   [out, err] = ricemath.knots.handle_reduce(b)
%
%   Inputs:
%     b  braid, struct strands, letters.
%
%   Outputs:
%     out  struct strands, len, letters.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('handle_reduce', b);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
