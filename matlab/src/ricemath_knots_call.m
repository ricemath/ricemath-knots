function varargout = ricemath_knots_call(name, varargin)
%RICEMATH_KNOTS_CALL Call one function of the C library through the MEX gateway.
%   [out1, ...] = ricemath_knots_call(name, arg1, ...)
%
%   Inputs:
%     name  character row vector, the Rust function name, for example 'writhe'.
%     arg   PD matrix, braid struct or non-negative integer array (no unit).
%           Real numeric and logical values are converted to double.
%
%   Outputs:
%     out   numeric array of the input shape or a struct with the C field names.
%
%   Errors:
%     ricemath:knots:<kind> with the detail text of the C status.
%
%   Copyright (c) 2026 Kevin J. Rice
args = cellfun(@to_double, varargin, 'UniformOutput', false);
[varargout{1:max(nargout, 1)}] = ricemath_knots_mex(name, args{:});
end

function x = to_double(x)
if isstruct(x)
    x = structfun(@to_double, x, 'UniformOutput', false);
elseif isnumeric(x) || islogical(x)
    x = double(x);
end
end
