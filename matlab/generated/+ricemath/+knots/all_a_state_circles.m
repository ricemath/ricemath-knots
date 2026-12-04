function [out] = all_a_state_circles(pd)
%ALL_A_STATE_CIRCLES Circles of the all-A state.
%   [out] = ricemath.knots.all_a_state_circles(pd)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row, labels 1..2n (no unit), n <= 64.
%
%   Outputs:
%     out  count, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('all_a_state_circles', pd);
