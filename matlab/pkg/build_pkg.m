function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside the checkout.
    %   archive = build_pkg(out_dir, mex_file) returns the tar.gz filename.
    %   mex_file must match the installing Octave platform and version.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = make_absolute_filename(out_dir);
    parent = out_dir;
    while ~exist(parent, 'dir')
        parent = fileparts(parent);
    end
    parent = canonicalize_file_name(parent);
    assert(~strcmp(parent, root) && ~strncmp(parent, [root filesep], length(root) + 1), ...
           'Package output must be outside the checkout');
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    assert(exist(mex_file, 'file') ~= 0, 'MEX file does not exist');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-knots-' version{1}];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(fullfile(root, 'matlab', 'generated', 'ricemath_knots_result.m'), inst);
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, names] = system(sprintf('python3 -I "%s" --list', generator));
    assert(status == 0, 'Cannot list bindings');
    fid = fopen(fullfile(package, 'INDEX'), 'w');
    assert(fid >= 0, 'Cannot write INDEX');
    close_index = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-knots >> Exact knot and braid invariants\nInvariants\n');
    for name = strsplit(strtrim(names), '\n')
        fprintf(fid, ' ricemath.knots.%s\n', name{1});
    end
    fprintf(fid, ' ricemath.knots.version\n');
    clear close_index;
    archive = fullfile(out_dir, ['ricemath-knots-' version{1} '.tar.gz']);
    tar(archive, {['ricemath-knots-' version{1}]}, stage);
end
