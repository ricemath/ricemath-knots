function [v, err] = version()
%VERSION The version of the core library.
%   [v] = ricemath.knots.version()
%
%   Inputs:
%
%   Outputs:
%     v  text.
%
%   Errors:
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[v, err] = ricemath_knots_result(2, nargout, 'version');
