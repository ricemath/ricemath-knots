function varargout = ricemath_knots_result(count, requested, name, varargin)
    % RICEMATH_KNOTS_RESULT Handle the optional error output for generated wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:count}] = ricemath_knots_call(name, varargin{:});
    if requested < count && ~isempty(varargout{count})
        error(['ricemath:knots:' varargout{count}.kind_name], '%s', varargout{count}.reason);
    end
