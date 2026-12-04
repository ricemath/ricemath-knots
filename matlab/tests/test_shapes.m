function test_shapes()
    % TEST_SHAPES Slice inputs and caller-buffer results through the MEX gateway.
    %   Expected low/coeffs below were printed by one Rust burau_matrix run for
    %   BraidWord::new(3, &[1, -2]); each integer is compared as double bits.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! expected_low = [0 0 1 0 0 0 0 -1 -1];
%! expected_coeffs = {[1 -1], [], [1], [1], [], [], [], [1], [-1 1]};
%! for letters = {[1 -2], [1; -2], int8([1 -2])}
%!   out = ricemath.knots.burau_matrix(struct('strands', 3, 'letters', letters{1}));
%!   assert(size(out), [9 1]);
%!   for k = 1:numel(out)
%!     assert(typecast(out(k).low, 'uint64'), typecast(double(expected_low(k)), 'uint64'));
%!     assert(out(k).len, numel(expected_coeffs{k}));
%!     assert(size(out(k).coeffs), [out(k).len 1]);
%!     assert(typecast(out(k).coeffs(:), 'uint64'), ...
%!            typecast(double(expected_coeffs{k}(:)), 'uint64'));
%!   end
%! end

%!test
%! for letters = {[], zeros(0, 1)}
%!   out = ricemath.knots.burau_matrix(struct('strands', 16, 'letters', letters{1}));
%!   assert(size(out), [256 1]);
%!   for k = 1:numel(out)
%!     assert(out(k).low, 0);
%!     if mod(k - 1, 17) == 0
%!       assert(out(k).coeffs, 1);
%!     else
%!       assert(size(out(k).coeffs), [0 1]);
%!     end
%!   end
%! end

%!error id=ricemath:knots:invalid_input ricemath.knots.burau_matrix(struct('strands', 2, 'letters', ones(1, 65)))
%!error id=ricemath:knots:invalid_input ricemath.knots.burau_matrix(struct('strands', 3, 'letters', ones(2)))
%!error id=ricemath:knots:invalid_input ricemath.knots.burau_matrix(struct('strands', 3, 'letters', sparse([1 -2])))
%!error id=ricemath:knots:invalid_input ricemath.knots.burau_matrix(struct('strands', 3, 'letters', [1 2i]))
%!error id=ricemath:knots:invalid_input ricemath.knots.burau_matrix(struct('strands', 1, 'letters', []))
%!error id=ricemath:knots:invalid_input ricemath.knots.burau_matrix(struct('strands', 2, 'letters', 2))

%!test
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(skipped, '');
