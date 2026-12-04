function test_part1()
%TEST_PART1 Octave tests of the MEX gateway and the generated wrappers (part 1).
%   Run by run_tests.m from the repository root, with RICEMATH_KNOTS_RESULTS set to the
%   fixture result file. The PD code of the trefoil is read from that file, not typed here.
%   The expected bits (3.0 and 1.0 as doubles) come from one Rust run of the fixture_results
%   example: the trefoil row t2_3 holds 4008000000000000 (3.0) and 3ff0000000000000 (1.0).
%
%   Copyright (c) 2026 Kevin J. Rice
end

%!function d = hex_double(h)
%!  d = typecast(uint32([hex2dec(h(9:16)), hex2dec(h(1:8))]), 'double');
%!endfunction

%!function h = double_hex(x)
%!  w = typecast(double(x), 'uint32');
%!  h = sprintf('%08x%08x', w(2), w(1));
%!endfunction

%!function pd = trefoil()
%!  fid = fopen(getenv('RICEMATH_KNOTS_RESULTS'), 'r');
%!  line = fgetl(fid);
%!  while ischar(line) && isempty(strfind(line, [char(9) 't2_3' char(9)]))
%!    line = fgetl(fid);
%!  end
%!  fclose(fid);
%!  fields = strsplit(line, char(9));
%!  pd = reshape(cellfun(@hex_double, strsplit(fields{5}, ',')), 4, []).';
%!endfunction

%!test
%! pd = trefoil();
%! assert(double_hex(ricemath.knots.knot_determinant(pd)), '4008000000000000');
%! assert(double_hex(ricemath.knots.is_tricolorable(pd)), '3ff0000000000000');
%! assert(double_hex(ricemath.knots.component_count(pd)), '3ff0000000000000');

%!test
%! pd = trefoil();
%! [lo, hi] = ricemath.knots.fox_coloring_count(pd, [3 5; 7 11]);
%! assert(size(lo), [2 2]);
%! assert(size(hi), [2 2]);
%! assert(lo(1, 1), 3 * 3);

%!error id=ricemath:knots:invalid_input ricemath.knots.knot_determinant([1 2 3])

%!test
%! text = fileread('Cargo.toml');
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'lineanchors', 'once');
%! assert(ricemath.knots.version(), tok{1});

%!test
%! [status, out] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! assert(numel(names) > 20);
%! for k = 1:numel(names)
%!   assert(exist(fullfile('matlab', 'generated', '+ricemath', '+knots', [names{k} '.m']), 'file'), 2);
%! end
