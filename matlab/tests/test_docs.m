function test_docs()
    % TEST_DOCS Keep the documented example equal to the executable file.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! doc = fileread('docs/matlab.md');
%! script = fileread('matlab/examples/example.m');
%! code = regexp(doc, '```matlab\n([\s\S]*?)```', 'tokens');
%! assert(any(cellfun(@(x) strcmp(x{1}, script), code)), 'Example script differs');
%! expected = regexp(doc, ...
%!   '<!-- expected output of matlab/examples/example.m -->\s*```text\n([\s\S]*?)```', ...
%!   'tokens', 'once');
%! assert(~isempty(expected), 'Missing expected output');
%! addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
%!         fullfile(pwd(), 'target/matlab'));
%! actual = evalc("run('matlab/examples/example.m')");
%! want = strsplit(expected{1}, '\n');
%! got = strsplit(actual, '\n');
%! assert(numel(got), numel(want), 'Example output line count');
%! for k = 1:numel(want)
%!   assert(strcmp(got{k}, want{k}), sprintf('Example output line %d: %s', k, got{k}));
%! end
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! for name = strsplit(strtrim(names), '\n')
%!   assert(~isempty(strfind(doc, ['rm_knots_' name{1}])), name{1});
%! end
