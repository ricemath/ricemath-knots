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
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[v, err] = ricemath_knots_result(2, nargout, 'version');
