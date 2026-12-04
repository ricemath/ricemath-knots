function v = version()
%VERSION The version of the ricemath knots core library.
%   v = ricemath.knots.version()
%
%   Outputs:
%     v  character row vector, for example the version of Cargo.toml.
%
%   Copyright (c) 2026 Kevin J. Rice
v = ricemath_knots_mex('version');
