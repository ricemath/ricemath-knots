function test_replay()
    % TEST_REPLAY Compare every native producer row with the MATLAB wrappers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function values = decode(words, raw)
%! if strcmp(words, '-')
%!   values = [];
%!   return;
%! end
%! words = strsplit(words, ',');
%! values = zeros(1, numel(words));
%! for k = 1:numel(words)
%!   h = words{k};
%!   bits = bitor(bitshift(uint64(hex2dec(h(1:8))), 32), uint64(hex2dec(h(9:16))));
%!   if raw == 1
%!     values(k) = double(typecast(bits, 'int64'));
%!   elseif raw == 2
%!     values(k) = double(bits);
%!   else
%!     values(k) = typecast(bits, 'double');
%!   end
%! end
%!endfunction

%!function args = arguments_for(name, v)
%! braids = {'braid_closure', 'exponent_sum', 'handle_reduce', ...
%!           'is_trivial_braid', 'burau_matrix'};
%! if any(strcmp(name, braids))
%!   args = {struct('strands', v(1), 'letters', v(2:end))};
%! elseif any(strcmp(name, {'braids_equal', 'sigma_compare'}))
%!   n = v(1);
%!   args = {struct('strands', v(2), 'letters', v(3:2+n)), ...
%!           struct('strands', v(3+n), 'letters', v(4+n:end))};
%! else
%!   lead = 0;
%!   if any(strcmp(name, {'fox_coloring_count', 'fox_coloring_count_mod', 'is_fox_colorable'}))
%!     lead = 1;
%!   elseif strcmp(name, 'linking_number')
%!     lead = 2;
%!   end
%!   args = [{reshape(v(lead+1:end), 4, []).'}, num2cell(v(1:lead))];
%! end
%!endfunction

%!function [got, want] = result_values(name, out, words)
%! want = decode(words, 0);
%! value = out{1};
%! if any(strcmp(name, {'fox_coloring_count', 'fox_coloring_count_mod'}))
%!   got = [out{1}, out{2}];
%!   want = decode(words, 2);
%! elseif strcmp(name, 'knot_determinant')
%!   got = value;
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
%!   got = [value.count, reshape(value.crossings.', 1, []), value.signs(:).'];
%!   if strcmp(name, 'remove_kinks')
%!     got = [got, out{2}];
%!   end
%! elseif isstruct(value) && isfield(value, 'letters')
%!   got = [value.strands, value.len, value.letters(:).'];
%! elseif isstruct(value)
%!   [z, v] = find(value.coeffs.' ~= 0);
%!   got = numel(v);
%!   raw = decode(words, 1);
%!   for k = 1:numel(v)
%!     got = [got, v(k)-33, z(k)-13, value.coeffs(v(k), z(k))];
%!     want(1+3*k) = raw(1+3*k);
%!   end
%! else
%!   got = value;
%! end
%!endfunction

%!test
%! names = {'alexander_polynomial', 'conway_polynomial', 'knot_determinant', ...
%!   'arf_invariant', 'braid_closure', 'exponent_sum', 'fox_coloring_count', ...
%!   'is_tricolorable', 'fox_coloring_count_mod', 'is_fox_colorable', ...
%!   'handle_reduce', 'is_trivial_braid', 'braids_equal', 'sigma_compare', ...
%!   'burau_matrix', 'component_count', 'writhe', 'linking_number', ...
%!   'kauffman_bracket', 'jones_polynomial', 'all_a_state_circles', ...
%!   'all_b_state_circles', 'is_plus_adequate', 'is_minus_adequate', ...
%!   'homfly_polynomial', 'braid_index_lower_bound', 'mirror', ...
%!   'seifert_circle_count', 'is_alternating', 'kink_count', 'remove_kinks'};
%! [status, bound] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(bound), '\n')), sort(names));
%! rows = strsplit(strtrim(fileread(getenv('RICEMATH_KNOTS_RESULTS'))), '\n');
%! seen = false(size(names));
%! started = tic();
%! for k = 1:numel(rows)-1
%!   fields = strsplit(rows{k}, char(9));
%!   index = str2double(fields{3}) + 1;
%!   seen(index) = true;
%!   name = names{index};
%!   args = arguments_for(name, decode(fields{5}, 0));
%!   count = 1 + any(strcmp(name, ...
%!     {'fox_coloring_count', 'fox_coloring_count_mod', 'remove_kinks'}));
%!   out = cell(1, count+1);
%!   [out{:}] = feval(['ricemath.knots.' name], args{:});
%!   err = out{end};
%!   context = [name ' ' fields{4}];
%!   if str2double(fields{7}) ~= 0
%!     assert(~isempty(err), context);
%!     assert(err.code == str2double(fields{7}), context);
%!     field = err.field;
%!     if isempty(field)
%!       field = '-';
%!     end
%!     assert(strcmp(field, fields{8}), context);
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
