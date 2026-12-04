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
%     ricemath:knots:<kind> with the detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'all_b_state_circles', pd);
