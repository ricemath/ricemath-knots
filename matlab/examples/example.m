% EXAMPLE Compute invariants and inspect a caller-owned error.
% Copyright (c) 2026 Kevin J. Rice
braid = struct('strands', 2, 'letters', [1 1 1]);
pd = ricemath.knots.braid_closure(braid);
fprintf('crossings: %.12g\n', pd.count);
fprintf('writhe: %.12g\n', ricemath.knots.writhe(pd.crossings));
fprintf('determinant: %.12g\n', ricemath.knots.knot_determinant(pd.crossings));
fprintf('tricolorable: %.12g\n', ricemath.knots.is_tricolorable(pd.crossings));
[unused, err] = ricemath.knots.linking_number(pd.crossings, 0, 1);
fprintf('linking: code=%.12g kind=%.12g position=%.12g field=%s\n', ...
        err.code, err.kind, err.position, err.field);
