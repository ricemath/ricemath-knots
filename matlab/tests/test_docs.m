% TEST_DOCS Keep the documented example equal to the executable file.
% Copyright (c) 2026 Kevin J. Rice
%!test
%! doc = fileread('docs/matlab.md');
%! script = fileread('matlab/examples/example.m');
%! code = regexp(doc, '```matlab\n([\s\S]*?)```', 'tokens');
%! assert(any(cellfun(@(x) strcmp(x{1}, script), code)), 'Example script differs');
%! expected = regexp(doc, ...
%!   '<!-- expected output of matlab/examples/example.m -->\s*```text\n([\s\S]*?)```', ...
%!   'tokens', 'once');
%! assert(~isempty(expected), 'Missing expected output');
%! actual = evalc(script);
%! want = strsplit(expected{1}, '\n');
%! got = strsplit(actual, '\n');
%! assert(numel(got), numel(want), 'Example output line count');
%! for k = 1:numel(want)
%!   assert(strcmp(got{k}, want{k}), sprintf('Example output line %d: %s', k, got{k}));
%! end
%! [out, err] = ricemath.knots.linking_number(zeros(0, 4), 0, 1);
%! assert(isempty(out));
%! assert([err.code err.kind err.position], [769 1 2]);
%! assert(err.field, 'j');
%! [out, err] = ricemath.knots.writhe([1 2 3]);
%! assert(isempty(out) && err.kind == 1);
%!error id=ricemath:knots:invalid_input ricemath.knots.linking_number(zeros(0, 4), 0, 1)
%!test
%! for primes = {4, [3 4]}
%!   [lo, hi, err] = ricemath.knots.fox_coloring_count(zeros(0, 4), primes{1});
%!   assert(isempty([lo hi]) && err.kind == 1);
%! end
%! [lo, hi, err] = ricemath.knots.fox_coloring_count(zeros(0, 4), [3 5]);
%! assert(isequal(lo, [3 5]) && isequal(hi, [0 0]) && isempty(err));
%! [pd, circles, err] = ricemath.knots.remove_kinks(zeros(0, 4));
%! assert(pd.count == 0 && circles == 0 && isempty(err));
%! [value, err] = ricemath.knots.version();
%! assert(ischar(value) && isempty(err));
%! [lo, hi, err] = ricemath.knots.fox_coloring_count(zeros(0, 4), zeros(0, 1));
%! assert(isempty(lo) && isempty(hi) && isempty(err));
%!function values = decode(words, raw)
%! values = [];
%! if ~strcmp(words, '-')
%!   types = {'double', 'int64', 'uint64'};
%!   values = double(typecast(hex2num(char(strsplit(words, ','))).', types{raw+1}));
%! end
%!endfunction
%!function args = arguments_for(name, v)
%! if any(strcmp(name, {'braid_closure', 'exponent_sum', 'handle_reduce', ...
%!                       'is_trivial_braid', 'burau_matrix'}))
%!   args = {struct('strands', v(1), 'letters', v(2:end))};
%! elseif any(strcmp(name, {'braids_equal', 'sigma_compare'}))
%!   n = v(1);
%!   args = {struct('strands', v(2), 'letters', v(3:2+n)), ...
%!           struct('strands', v(3+n), 'letters', v(4+n:end))};
%! else
%!   lead = any(strcmp(name, ...
%!     {'fox_coloring_count', 'fox_coloring_count_mod', 'is_fox_colorable'}));
%!   lead = lead + 2 * strcmp(name, 'linking_number');
%!   args = [{reshape(v(lead+1:end), 4, []).'}, num2cell(v(1:lead))];
%! end
%!endfunction
%!function [got, want] = result_values(name, out, words)
%! want = decode(words, 0);
%! value = out{1};
%! got = value;
%! if any(strcmp(name, {'fox_coloring_count', 'fox_coloring_count_mod', 'knot_determinant'}))
%!   got = [out{1:end-1}];
%!   want = decode(words, 2);
%! elseif isstruct(value) && isfield(value, 'low')
%!   got = [];
%!   raw = decode(words, 1);
%!   offset = 0;
%!   for p = value(:).'
%!     got = [got, p.low, p.len, p.coeffs(:).'];
%!     want(offset+3:offset+2+p.len) = raw(offset+3:offset+2+p.len);
%!     offset = offset + 2 + p.len;
%!   end
%! elseif isstruct(value) && isfield(value, 'crossings')
%!   got = [value.count, reshape(value.crossings.', 1, []), value.signs(:).', out{2:end-1}];
%! elseif isstruct(value) && isfield(value, 'letters')
%!   got = [value.strands, value.len, value.letters(:).'];
%! elseif isstruct(value)
%!   [z, v, coefficients] = find(value.coeffs.');
%!   got = [numel(v), reshape([v.'-33; z.'-13; coefficients.'], 1, [])];
%!   raw = decode(words, 1);
%!   want(4:3:end) = raw(4:3:end);
%! end
%!endfunction
%!test
%! names = {'alexander_polynomial', 'conway_polynomial', 'knot_determinant', 'arf_invariant', ...
%!   'braid_closure', 'exponent_sum', 'fox_coloring_count', 'is_tricolorable', ...
%!   'fox_coloring_count_mod', 'is_fox_colorable', 'handle_reduce', 'is_trivial_braid', ...
%!   'braids_equal', 'sigma_compare', 'burau_matrix', 'component_count', 'writhe', ...
%!   'linking_number', 'kauffman_bracket', 'jones_polynomial', 'all_a_state_circles', ...
%!   'all_b_state_circles', 'is_plus_adequate', 'is_minus_adequate', 'homfly_polynomial', ...
%!   'braid_index_lower_bound', 'mirror', 'seifert_circle_count', 'is_alternating', ...
%!   'kink_count', 'remove_kinks'};
%! [status, bound] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(bound), '\n')), sort(names));
%! rows = strsplit(strtrim(fileread(getenv('RICEMATH_KNOTS_RESULTS'))), '\n');
%! for name = names
%!   assert(~isempty(strfind(fileread('docs/matlab.md'), ['### ' name{1}])), name{1});
%! end
%! seen = false(size(names));
%! started = tic();
%! for k = 1:numel(rows)-1
%!   fields = strsplit(rows{k}, char(9));
%!   index = str2double(fields{3}) + 1;
%!   seen(index) = true;
%!   name = names{index};
%!   out = cell(1, 2 + any(strcmp(name, ...
%!     {'fox_coloring_count', 'fox_coloring_count_mod', 'remove_kinks'})));
%!   args = arguments_for(name, decode(fields{5}, 0));
%!   [out{:}] = feval(['ricemath.knots.' name], args{:});
%!   err = out{end};
%!   context = [name ' ' fields{4}];
%!   if str2double(fields{7}) ~= 0
%!     assert(~isempty(err), context);
%!     assert(err.code == str2double(fields{7}), context);
%!     assert(err.kind == mod(err.code, 256) && err.position == floor(err.code/256)-1, context);
%!     assert(strcmp(err.field, strrep(fields{8}, '-', '')), context);
%!     assert(err.set == 0 && err.expected == 0 && err.found == 0 && err.index == 0, context);
%!     assert(err.expected_value == 0 && err.found_value == 0, context);
%!   else
%!     assert(isempty(err), context);
%!     [got, want] = result_values(name, out, fields{6});
%!     assert(isequal(num2hex(got(:)), num2hex(want(:))), context);
%!   end
%! end
%! assert(all(seen), ['Functions without rows: ' strjoin(names(~seen), ', ')]);
%! assert(str2double(rows{end}(5:end)), numel(rows)-1);
%! assert(toc(started) < 60, 'Replay exceeds one minute');
%!test
%! % Given each public call, the page must explain it and replay its example.
%! doc = fileread('docs/matlab.md');
%! names = dir('matlab/generated/+ricemath/+knots/*.m');
%! for item = names.'
%!   name = item.name(1:end-2);
%!   body = regexp(doc, ['### ' name '\n([\s\S]*?)(?=\n### |\n## |$)'], ...
%!                 'tokens', 'once');
%!   assert(~isempty(body), name);
%!   assert(~isempty(strfind(body{1}, '<!-- replay -->')), [name ': replay block']);
%!   for label = {'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'}
%!     assert(~isempty(strfind(body{1}, ['**' label{1} ':**'])), [name ': ' label{1}]);
%!   end
%! end
%! blocks = regexp(doc, ...
%!   '<!-- replay -->\s*```matlab\n([\s\S]*?)```\s*```text\n([\s\S]*?)```', 'tokens');
%! assert(numel(blocks) == numel(names) + 1, 'One example per function and a caught error');
%! started = tic();
%! for block = blocks
%!   assert(strcmp(evalc(block{1}{1}), block{1}{2}), block{1}{1});
%! end
%! assert(toc(started) < 60, 'Page examples exceed one minute');
