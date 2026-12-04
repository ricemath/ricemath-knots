function [out, err] = all_b_state_circles(pd)
%ALL_B_STATE_CIRCLES Circles of the all-B state.
%   [out] = ricemath.knots.all_b_state_circles(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  count, as double.
%
%   Errors:
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'all_b_state_circles', pd);
