function [out, err] = burau_matrix(b)
%BURAU_MATRIX Unreduced Burau matrix in t, in row-major order.
%   [out] = ricemath.knots.burau_matrix(b)
%
%   Inputs:
%     b  braid, struct strands, letters (real vector; empty allowed).
%
%   Outputs:
%     out  strands-squared column of structs low, len, coeffs.
%
%   Errors:
%     Optional last output err: empty on success; C status and detail on failure.
%     Omitting err raises ricemath:knots:<kind> on failure.
%
%   Copyright (c) 2026 Kevin J. Rice
[out, err] = ricemath_knots_result(2, nargout, 'burau_matrix', b);
