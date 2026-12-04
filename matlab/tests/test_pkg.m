function test_pkg(folder, mex_file)
    % TEST_PKG Install and load in an isolated Octave process.
    % Copyright (c) 2026 Kevin J. Rice
    addpath(fullfile(pwd(), 'matlab', 'pkg'));
    forbidden = fullfile(pwd(), 'matlab', 'package-output-forbidden');
    assert(~exist(forbidden, 'dir'));
    fail('build_pkg(forbidden, mex_file)', 'outside the checkout');
    assert(~exist(forbidden, 'dir'));
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    pkg('prefix', fullfile(folder, 'prefix'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    metadata = fileread(fullfile(pwd(), 'matlab/pkg/DESCRIPTION'));
    cargo = fileread('Cargo.toml');
    version = regexp(cargo, '^version\s*=\s*"([^"]+)"', ...
                     'tokens', 'lineanchors', 'once');
    assert(~isempty(strfind(metadata, ['Version: ' version{1}])));
    copyright = regexp(fileread('LICENSE-MIT'), 'Copyright[^\n]+', 'match', 'once');
    for field = {'Author', 'Maintainer'}
        assert(~isempty(strfind(metadata, [field{1} ': ' copyright])));
    end
    unpacked = fullfile(folder, 'unpacked');
    untar(archive, unpacked);
    package = fullfile(unpacked, ['ricemath-knots-' version{1}]);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(strcmp(fileread(fullfile(package, license{1})), fileread(license{1})));
    end
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-knots');
    assert(strncmp(which('ricemath_knots_mex'), folder, length(folder)));
    assert(strncmp(which('ricemath.knots.writhe'), folder, length(folder)));
    assert(ricemath.knots.writhe(zeros(0, 4)), 0);
    cleanup = onCleanup(@() pkg('uninstall', 'ricemath-knots'));
    pkg('unload', 'ricemath-knots');
end

%!test
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! mex_file = which('ricemath_knots_mex');
%! command = sprintf(['XDG_CONFIG_HOME="%s" octave --no-gui --no-window-system ' ...
%!   '--norc --quiet --eval "addpath(fullfile(pwd(), ''matlab/tests'')); ' ...
%!   'test_pkg(''%s'', ''%s'')"'], ...
%!   folder, folder, mex_file);
%! [status, output] = system(command);
%! assert(status == 0, output);
