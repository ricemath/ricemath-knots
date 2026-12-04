function [out] = braid_closure(b)
%BRAID_CLOSURE Close the braid.
%   [out] = ricemath.knots.braid_closure(b)
%
%   Inputs:
%     b  braid: struct with strands (2..16) and letters (+/-(1..strands-1)).
%
%   Outputs:
%     out  struct count, crossings, signs.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('braid_closure', b);
