function [out, err] = all_a_state_circles(pd)
%ALL_A_STATE_CIRCLES Circles of the all-A state.
%   [out] = ricemath.knots.all_a_state_circles(pd)
%
%   Inputs:
%     pd  PD code, real n-by-4 matrix (no unit).
%
%   Outputs:
%     out  count, as double.
%
%   Errors:
%     Optional err returns C status and detail; otherwise raises ricemath:knots:<kind>.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'all_a_state_circles', pd);
