function [out] = linking_number(pd, i, j)
%LINKING_NUMBER The linking number of two components.
%   [out] = ricemath.knots.linking_number(pd, i, j)
%
%   Inputs:
%     pd  PD code: real n-by-4 matrix, one crossing per row, labels 1..2n (no unit), n <= 64.
%     i  zero-based component index (no unit); an array broadcasts.
%     j  zero-based component index (no unit); an array broadcasts.
%
%   Outputs:
%     out  integer, as double.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text. Kinds: invalid_input, no_value,
%     null_pointer, panic, unknown_error.
%
%   Copyright (c) 2026 Kevin J. Rice
[out] = ricemath_knots_call('linking_number', pd, i, j);
