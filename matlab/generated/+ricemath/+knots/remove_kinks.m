function [out, out_circles, err] = remove_kinks(pd)
%REMOVE_KINKS Call remove_kinks of the ricemath knots C library.
%   [out, out_circles] = ricemath.knots.remove_kinks(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  struct count, crossings, signs.
%     out_circles  count, as double.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, out_circles, err] = ricemath_knots_result(3, nargout, 'remove_kinks', pd);
