function [out, err] = mirror(pd)
%MIRROR Mirror the diagram.
%   [out] = ricemath.knots.mirror(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  struct count, crossings, signs.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'mirror', pd);
