function [v] = version()
%VERSION The version of the core library.
%   [v] = ricemath.knots.version()
%
%   Inputs:
%
%   Outputs:
%     v  text.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[v] = ricemath_knots_call('version');
