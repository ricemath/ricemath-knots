function test_errors()
    % TEST_ERRORS Optional error results preserve codes and caller-owned details.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! [out, err] = ricemath.knots.linking_number(zeros(0, 4), 0, 1);
%! assert(isempty(out));
%! assert(err.code, 769);
%! assert(err.kind, 1);
%! assert(err.position, 2);
%! assert(err.field, 'j');
%! assert(err.set, 0);
%! assert(err.expected, 0);
%! [out, err] = ricemath.knots.writhe(zeros(0, 4));
%! assert(out, 0);
%! assert(isempty(err));
%! [lo, hi, err] = ricemath.knots.fox_coloring_count(zeros(0, 4), 4);
%! assert(isempty(lo) && isempty(hi));
%! assert(err.kind, 1);
%! [out, err] = ricemath.knots.writhe([1 2 3]);
%! assert(isempty(out));
%! assert(err.kind, 1);

%!error id=ricemath:knots:invalid_input ricemath.knots.linking_number(zeros(0, 4), 0, 1)

%!test
%! [lo, hi, err] = ricemath.knots.fox_coloring_count(zeros(0, 4), [3 4]);
%! assert(isempty(lo) && isempty(hi) && err.kind == 1);
%! [lo, hi, err] = ricemath.knots.fox_coloring_count(zeros(0, 4), [3 5]);
%! assert(isequal(lo, [3 5]) && isequal(hi, [0 0]) && isempty(err));
%! [pd, circles, err] = ricemath.knots.remove_kinks(zeros(0, 4));
%! assert(pd.count == 0 && circles == 0 && isempty(err));
%! [value, err] = ricemath.knots.version();
%! assert(ischar(value) && isempty(err));
%! [lo, hi, err] = ricemath.knots.fox_coloring_count(zeros(0, 4), zeros(0, 1));
%! assert(isempty(lo) && isempty(hi) && isempty(err));
