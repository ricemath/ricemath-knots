function test_pkg()
    % TEST_PKG Install and load only from a temporary local package prefix.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function restore_pkg(prefix, arch, list, old_path, folder)
%! pkg('prefix', prefix, arch);
%! pkg('local_list', list);
%! path(old_path);
%! if exist(folder, 'dir')
%!   rmdir(folder, 's');
%! end
%!endfunction

%!test
%! addpath('matlab/pkg');
%! folder = tempname();
%! mkdir(folder);
%! [prefix, arch] = pkg('prefix');
%! list = pkg('local_list');
%! old_path = path();
%! cleanup = onCleanup(@() restore_pkg(prefix, arch, list, old_path, folder));
%! archive = build_pkg(fullfile(folder, 'build'), which('ricemath_knots_mex'));
%! pkg('prefix', fullfile(folder, 'prefix'), fullfile(folder, 'arch'));
%! pkg('local_list', fullfile(folder, 'packages'));
%! pkg('install', '-local', archive);
%! rmpath('matlab/src', 'matlab/generated', 'target/matlab');
%! pkg('load', 'ricemath-knots');
%! assert(strncmp(which('ricemath_knots_mex'), folder, length(folder)));
%! assert(strncmp(which('ricemath.knots.writhe'), folder, length(folder)));
%! assert(ricemath.knots.writhe(zeros(0, 4)), 0);
%! pkg('unload', 'ricemath-knots');
%! pkg('uninstall', 'ricemath-knots');
