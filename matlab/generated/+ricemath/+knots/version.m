function [v, err] = version()
%VERSION The version of the core library.
%   [v, err] = ricemath.knots.version()
%
%   Inputs:
%
%   Outputs:
%     v  text.
%     err  Empty on success; C status and detail on failure.
%   Omitting err raises ricemath:knots:<kind> on failure.
%   Copyright (c) 2026 Kevin J. Rice
[v, err] = ricemath_knots_call('version');
if nargout < 2 && ~isempty(err)
    error(['ricemath:knots:' err.kind_name], '%s', err.reason);
end
end
