function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway (part 1); run by run_tests.m from the repo root.
    %   The trefoil PD code comes from the fixture result file. Expected bits come from one Rust
    %   run (fixture_results, row t2_3): 3.0 is 4008000000000000, 1.0 is 3ff0000000000000.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function h = hx(x)
%!  w = typecast(double(x), 'uint32');
%!  h = sprintf('%08x%08x', w(2), w(1));
%!endfunction

%!function pd = trefoil()
%!  rows = strsplit(fileread(getenv('RICEMATH_KNOTS_RESULTS')), "\n");
%!  row = rows{find(~cellfun(@isempty, strfind(rows, [char(9) 't2_3' char(9)])), 1)};
%!  h = strsplit(strsplit(row, char(9)){5}, ',');
%!  v = cellfun(@(s) typecast(uint32([hex2dec(s(9:16)), hex2dec(s(1:8))]), 'double'), h);
%!  pd = reshape(v, 4, []).';
%!endfunction

%!test
%! pd = trefoil();
%! assert(hx(ricemath.knots.knot_determinant(pd)), '4008000000000000');
%! assert(hx(ricemath.knots.is_tricolorable(pd)), '3ff0000000000000');
%! assert(hx(ricemath.knots.component_count(pd)), '3ff0000000000000');

%!test
%! [lo, hi] = ricemath.knots.fox_coloring_count(trefoil(), [3 5; 7 11]);
%! assert(size(lo), [2 2]);
%! assert(size(hi), [2 2]);

%!error id=ricemath:knots:invalid_input ricemath.knots.knot_determinant([1 2 3])

%!test
%! pattern = '^version\s*=\s*"([^"]+)"';
%! tok = regexp(fileread('Cargo.toml'), pattern, 'tokens', 'lineanchors', 'once');
%! assert(ricemath.knots.version(), tok{1});

%!test
%! [status, out] = system('python3 -I tools/matlab/gen_mex.py --list');
%! names = strsplit(strtrim(out), "\n");
%! assert(status == 0 && numel(names) > 20);
%! for k = 1:numel(names)
%!   assert(exist(['matlab/generated/+ricemath/+knots/' names{k} '.m'], 'file'), 2);
%! end

%!test
%! pd = trefoil();
%! mirrored = ricemath.knots.mirror(pd);
%! restored = ricemath.knots.mirror(mirrored.crossings);
%! assert(restored.crossings, pd);
%! assert(mirrored.count, size(pd, 1));
%! assert(size(mirrored.signs), [size(pd, 1), 1]);
%! poly = ricemath.knots.alexander_polynomial(pd);
%! assert(numel(poly.coeffs), poly.len);
%! powers = poly.low + (0:poly.len - 1);
%! assert(abs(sum(poly.coeffs(:).' .* (-1).^powers)), ricemath.knots.knot_determinant(pd));
%! homfly = ricemath.knots.homfly_polynomial(pd);
%! assert(size(homfly.coeffs), [64 32]);
%! braid = struct('strands', 2, 'letters', [1 -1]);
%! reduced = ricemath.knots.handle_reduce(braid);
%! assert(reduced.strands, braid.strands);
%! assert(reduced.len, numel(reduced.letters));
%! assert(ricemath.knots.is_trivial_braid(reduced), 1);
