function varargout = ricemath_knots_call(name, varargin)
    % RICEMATH_KNOTS_CALL Call one function of the C library through the MEX gateway.
    %   [out1, ...] = ricemath_knots_call(name, arg1, ...)
    %   name is the Rust function name; args are PD matrices, braid structs or non-negative
    %   integer arrays (no unit), converted to double. Outputs are arrays or structs.
    %   burau_matrix accepts a braid with a real letters vector (including empty).
    %   Its output is a column of Laurent structs in row-major matrix order;
    %   the gateway sizes the caller buffer and workspace internally.
    %   Errors: ricemath:knots:<kind> with the detail text of the C status.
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
