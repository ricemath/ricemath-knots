function varargout = ricemath_knots_result(count, requested, name, varargin)
    % RICEMATH_KNOTS_RESULT Handle the optional error output for generated wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:count}] = ricemath_knots_call(name, varargin{:});
    err = varargout{count};
    if requested < count && ~isempty(err)
        error(['ricemath:knots:' err.kind_name], '%s', err.reason);
    end
end
