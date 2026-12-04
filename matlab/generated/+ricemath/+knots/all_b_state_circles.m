function [out] = all_b_state_circles(pd)
%ALL_B_STATE_CIRCLES Circles of the all-B state.
%   [out] = ricemath.knots.all_b_state_circles(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row (no unit), n <= 64.
%
%   Outputs:
%     out  count, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('all_b_state_circles', pd);
