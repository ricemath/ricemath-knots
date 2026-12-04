function [out] = all_a_state_circles(pd)
%ALL_A_STATE_CIRCLES Circles of the all-A state.
%   [out] = ricemath.knots.all_a_state_circles(pd)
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
[out] = ricemath_knots_call('all_a_state_circles', pd);
