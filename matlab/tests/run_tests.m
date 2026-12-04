function failures = run_tests()
%RUN_TESTS Run the %!test blocks of every matlab/tests/test_*.m file.
%   failures = run_tests()
%
%   Outputs:
%     failures  number of failed tests (no unit); zero means success.
%
%   Copyright (c) 2026 Kevin J. Rice
here = fileparts(mfilename('fullpath'));
files = dir(fullfile(here, 'test_*.m'));
failures = 0;
for k = 1:numel(files)
    [n, nmax] = test(fullfile(here, files(k).name), 'quiet');
    failures = failures + (nmax - n);
end
printf('run_tests: %d failed\n', failures);
end
