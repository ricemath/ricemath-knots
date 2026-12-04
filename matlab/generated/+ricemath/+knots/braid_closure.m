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
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'braid_closure', b);
