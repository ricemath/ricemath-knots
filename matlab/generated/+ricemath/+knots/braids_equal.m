function [out, err] = braids_equal(a, b)
%BRAIDS_EQUAL Test braid equality; at most `MAX_WORK_LETTERS` work letters.
%   [out, err] = ricemath.knots.braids_equal(a, b)
%
%   Inputs:
%     a  braid, struct strands, letters.
%     b  braid, struct strands, letters.
%
%   Outputs:
%     out  integer, as double.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_call('braids_equal', a, b);
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
