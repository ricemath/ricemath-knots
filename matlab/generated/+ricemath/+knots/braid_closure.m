function [out, err] = braid_closure(b)
%BRAID_CLOSURE Close the braid.
%   [out] = ricemath.knots.braid_closure(b)
%
%   Inputs:
%     b  braid, struct strands, letters.
%
%   Outputs:
%     out  struct count, crossings, signs.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'braid_closure', b);
