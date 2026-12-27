import './platform-template.mjs';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = 'c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function runGate(options = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(root, 'bin');
    const prefix = join(root, 'js-tools');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    writeFileSync(join(root, 'tools/gate.sh'), gate);
    for (const name of ['@types/node', 'typescript-eslint']) {
      if (options.missingModule !== name) {
        mkdirSync(join(prefix, 'node_modules', name), { recursive: true });
      }
    }
    function stub(name, body) {
      writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    stub('dirname', 'printf "%s\\n" "${1%/*}"');
    for (const name of tools) {
      if (name === options.missingTool) continue;
      stub(name, name === 'cobc' ? 'echo "cobc (GnuCOBOL) 3.2.0"' : 'exit 0');
    }
    if (options.missingTool !== 'cargo') {
      stub('cargo', `if [[ "$2" == --version ]]; then
  [[ "$1" != '${options.missingComponent ?? ''}' ]] || exit 1
  exit 0
fi
printf 'unexpected cargo invocation\\n' >&2
exit 73`);
    }
    if (options.missingTool !== 'rustup') {
      stub('rustup', options.rustupFails ? 'exit 9' :
        `printf '%s\\n' ${targets.filter((target) => target !== options.missingTarget).join(' ')}`);
    }
    if (options.missingModule === 'pytest') stub('python3', 'exit 1');
    if (options.missingModule === 'Test2::V0') stub('perl', 'exit 1');
    if (options.workflow !== undefined) {
      mkdirSync(join(root, '.github/workflows'), { recursive: true });
      writeFileSync(join(root, '.github/workflows/ci.yml'), options.workflow);
    }
    // Use the real Node only for workflow validation; the recursive test step is stubbed.
    stub('node', `if [[ "$1" == --test ]]; then exit 0; fi\nexec '${process.execPath}' "$@"`);
    if (options.missingTool === 'node') {
      rmSync(join(bin, 'node'));
    }
    return spawnSync('/bin/bash', ['tools/gate.sh'], {
      cwd: root,
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: prefix },
      encoding: 'utf8',
      timeout: 3000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function failure(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const name of tools) {
  test(`missing tool ${name} fails before Cargo`, () => {
    failure(runGate({ missingTool: name }), `required tool ${name} is not installed`);
  });
}
for (const name of targets) {
  test(`missing Rust target ${name}`, () => {
    failure(runGate({ missingTarget: name }),
      `required Rust target ${name} is not installed (rustup target add ${name})`);
  });
}
test('rustup failure is explicit', () => {
  failure(runGate({ rustupFails: true }), 'cannot list installed Rust targets');
});
for (const name of ['pytest', 'Test2::V0', '@types/node', 'typescript-eslint']) {
  test(`missing module ${name}`, () => {
    const language = name === 'pytest' ? 'Python' : name === 'Test2::V0' ? 'Perl' : 'JavaScript';
    failure(runGate({ missingModule: name }), `required ${language} module ${name} is missing`);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`missing Rust component ${name}`, () => {
    failure(runGate({ missingComponent: component }), `required Rust component ${name} is missing`);
  });
}
test('workflow rejects an action tag', () => {
  failure(runGate({ workflow: '    - uses: actions/checkout@v4\n' }),
    'workflow action must use a full commit hash and tag comment');
});
for (const [name, workflow] of [
  ['no workflow folder', undefined],
  ['empty workflow', 'name: CI\n'],
  ['pinned action', `    - uses: actions/checkout@${'a'.repeat(40)} # v4\n`],
]) {
  test(`workflow accepts ${name}`, () => {
    const result = runGate({ workflow });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stderr, /unexpected cargo invocation/);
    assert.doesNotMatch(result.stderr, /gate: ERROR:/);
  });
}

test('only repository-file guards may skip checks', () => {
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED') && !/SKIPPED: (?:gnatformat|gnatcheck|gnatprove|\$\{tool\})/.test(line));
  assert.equal(skips.length, 6);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (?:no C files|no JavaScript files|no wasm\/js JavaScript files for TypeScript checking|excel\/(?:tools\/addin\.mjs|manifest\.xml) is not present)/);
  }
  assert.doesNotMatch(gate, /\b(?:have|have_go|xll_ready)\b|rustc --print sysroot/);
  assert.equal(gate.match(/export PATH=/g)?.length, 1);
  assert.doesNotMatch(gate, /CGO_ENABLED=0 go test/);
});

for (const action of [
  'actions/checkout@v4 # v4',
  `actions/checkout@${'a'.repeat(39)} # v4`,
  `actions/checkout@${'a'.repeat(41)} # v4`,
  `actions/checkout@${'g'.repeat(40)} # v4`,
  `actions/checkout@${'a'.repeat(40)}`,
]) {
  test(`workflow rejects invalid pin ${action}`, () => {
    failure(runGate({ workflow: `    - uses: ${action}\n` }),
      'workflow action must use a full commit hash and tag comment');
  });
}
test('workflow accepts a pinned reusable workflow path', () => {
  const result = runGate({
    workflow: `    uses: owner/repo/.github/workflows/check.yml@${'A'.repeat(40)} # v1\n`,
  });
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
});

test('Given the gate targets, when Rust is provisioned, then the toolchain declares every target', () => {
  const toolchain = readFileSync(new URL('../../rust-toolchain.toml', import.meta.url), 'utf8');
  const declared = toolchain.match(/^targets\s*=\s*\[([^\]]*)\]/m)?.[1] ?? '';
  const required = gate.match(/for target in ([^;]+); do/)?.[1].trim().split(/\s+/);
  assert.deepEqual(required, targets);
  for (const target of required) {
    assert.ok(declared.includes(`"${target}"`), `rust-toolchain.toml must provision ${target}`);
  }
});

function runReleaseCheck(transform = () => {}) {
  const script = gate.match(/python3 -I - <<'PYRELEASE'\n([\s\S]*?)\nPYRELEASE/);
  assert.ok(script, 'the gate must contain the release-file validation step');
  const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    const files = {
      'CITATION.cff': readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8'),
      '.zenodo.json': readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8'),
    };
    transform(files);
    for (const [name, content] of Object.entries(files)) writeFileSync(join(root, name), content);
    return spawnSync('python3', ['-I', '-c', script[1]], {
      cwd: root, encoding: 'utf8', timeout: 3000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given real release files, when the gate validates them, then owner fields are empty and validation passes', () => {
  const result = runReleaseCheck();
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const field of ['doi', 'orcid', 'date-released']) {
  test(`Given CITATION.cff with filled ${field}, when validated, then the gate rejects it`, () => {
    const result = runReleaseCheck((files) => {
      files['CITATION.cff'] += `\n${field}: "filled"\n`;
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}
for (const field of ['doi', 'publication_date', 'orcid']) {
  test(`Given Zenodo metadata with filled ${field}, when validated, then the gate rejects it`, () => {
    const result = runReleaseCheck((files) => {
      const zenodo = JSON.parse(files['.zenodo.json']);
      if (field === 'orcid') zenodo.creators[0].orcid = 'filled';
      else zenodo[field] = 'filled';
      files['.zenodo.json'] = JSON.stringify(zenodo);
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

const packageFiles = [
  'Cargo.toml', 'Cargo.toml.orig', 'Cargo.lock', '.cargo_vcs_info.json', 'README.md', 'LICENSE-MIT',
  'LICENSE-APACHE', 'NOTICE', 'PROVENANCE.md', 'CHANGELOG.md', 'CITATION.cff', 'src/lib.rs',
  'tests/doc_examples.rs', 'examples/validation_report.rs', 'docs/guide/index.md',
  'spec/arf.yaml',
];

function runPackageCheck(list, exitCode = 0) {
  const script = gate.match(/python3 -I - <<'PYPACKAGE'\n([\s\S]*?)\nPYPACKAGE/);
  assert.ok(script, 'the gate must contain the crates.io package step');
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeFileSync(join(root, 'list.txt'), list.map((path) => `${path}\n`).join(''));
    writeFileSync(join(bin, 'cargo'), `#!/bin/sh\ncat "${join(root, 'list.txt')}"\nexit ${exitCode}\n`,
      { mode: 0o755 });
    for (const name of ['Cargo.toml', 'README.md']) writeFileSync(join(root, name), `${name}\n`);
    return spawnSync('python3', ['-I', '-c', script[1]], {
      cwd: root, encoding: 'utf8', timeout: 3000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given the package list of this repository, when the gate checks it, then it passes with count and size', () => {
  const result = runPackageCheck(packageFiles);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: 16 files, archive \d+ bytes$/m);
});

test('Given a package list with tools/lint/run.sh, when checked, then the gate names the path', () => {
  const result = runPackageCheck([...packageFiles, 'tools/lint/run.sh']);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: path not allowed in the package: tools\/lint\/run\.sh/);
});

test('Given a package list with the extra path PLAN.md, when checked, then the gate names the path', () => {
  const result = runPackageCheck([...packageFiles, 'PLAN.md']);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /path not allowed in the package: PLAN\.md/);
});

test('Given a package list without LICENSE-MIT, when checked, then the gate rejects it', () => {
  const result = runPackageCheck(packageFiles.filter((path) => path !== 'LICENSE-MIT'));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required file missing from the package: LICENSE-MIT/);
});

test('Given a cargo that exits 1, when the package step runs, then the gate fails', () => {
  const result = runPackageCheck(packageFiles, 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.doesNotMatch(workflow, /tools\/gate\.sh/);
  assert.match(workflow, /^# Publishes to crates\.io when a v\* tag is pushed\./);
  for (const line of workflow.split('\n').filter((line) => line.includes('uses:'))) {
    assert.match(line, /uses: [\w-]+\/[\w-]+@[a-f0-9]{40} # (v[\d.]+|stable)$/);
  }
  const [head, publish] = workflow.split('\n  publish-crate:\n');
  assert.ok(publish, 'release.yml must have the job publish-crate');
  assert.match(publish, /^ {4}needs: check$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m);
  assert.match(publish, /^ {4}permissions:\n {6}contents: read\n/m);
  assert.ok(head.includes('cargo package --locked'), 'job check must run cargo package --locked');
  assert.ok(head.includes('cargo test --workspace --locked --release'), 'job check must run the tests');
  assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^ {6}id-token: write$/m);
  assert.match(publish, /id: exists/);
  assert.match(publish, /curl -sf "https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}"/);
  assert.match(publish, /^ {6}- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n/m);
}

test('Given release.yml, when read, then it runs on v tags and publishes with trusted publishing', () => {
  checkReleaseWorkflow(readFileSync(new URL('./release.yml', import.meta.url), 'utf8'));
});

test('Given a stored crates.io secret in release.yml, when checked, then the workflow is rejected', () => {
  const workflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  checkReleaseWorkflow(workflow);
  const misplaced = workflow + '      - run: echo misplaced token\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n';
  assert.throws(() => checkReleaseWorkflow(misplaced), assert.AssertionError);
});

test('Given CI, when push or pull_request occurs, then pinned actions check out the repository and run the gate in order', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /permissions:\n  contents: read\n/);
  assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n/);
  for (const line of workflow.split('\n').filter((line) => line.includes('uses:'))) {
    assert.match(line, /uses: actions\/[\w-]+@[a-f0-9]{40} # v[\d.]+$/);
  }
  let previous = -1;
  for (const step of [
    'uses: actions/checkout@',
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh',
  ]) {
    const current = workflow.indexOf(step);
    assert.ok(current > previous, `workflow must include ${step} in order`);
    previous = current;
  }
});

test('Given the gate job, when it starts, then it runs in the shared gate image by sha256 digest', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^ {4}container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}\n/m);
  assert.match(workflow, /^ {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046$/m);
  assert.doesNotMatch(workflow, /ricemath-gate:[^@\s]*@?/);
});

test('Given the gate job checkout, when it runs, then fetch-depth is 0', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /uses: actions\/checkout@[a-f0-9]{40} # v[\d.]+\n {8}with:\n {10}fetch-depth: 0\n/);
});

test('Given the gate job, when it runs, then git trusts the workspace with safe.directory', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/);
});

test('Given the gate job, when it runs, then no step installs a tool or language', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.doesNotMatch(workflow, /uses: actions\/setup-(node|go|python)@/);
  assert.doesNotMatch(workflow, /rustup (toolchain install|default|target add|component add)/);
  assert.doesNotMatch(workflow, /\b(apt-get|apt|npm install|pip|cpanm|go install|cargo install)\b/);
});

test('gate fails when a workflow names a retired macOS runner', () => {
  const block = gate.split("<<'JSRUNNERS'\n")[1].split('\nJSRUNNERS')[0];
  const run = (body) => {
    const root = mkdtempSync(join(tmpdir(), 'gate-runners-'));
    try {
      mkdirSync(join(root, '.github/workflows'), { recursive: true });
      writeFileSync(join(root, '.github/workflows/wheels.yml'), body);
      return spawnSync(process.execPath, ['--input-type=module'], { cwd: root, input: block, encoding: 'utf8' });
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  };
  assert.equal(run('runs-on: macos-15\n').status, 0);
  const retired = run('  - { os: macos-14, target: aarch64-apple-darwin }\n');
  assert.equal(retired.status, 1);
  assert.match(retired.stderr, /retired macOS runner/);
  assert.equal(run('  - { os: macos-13, target: x86_64-apple-darwin }\n').status, 1);
});

function runVersionCheck(crate, python) {
  const script = gate.match(/python3 -I - <<'PYVERSION'\n([\s\S]*?)\nPYVERSION/);
  assert.ok(script, 'the gate must contain the version step');
  const root = mkdtempSync(join(tmpdir(), 'gate-version-'));
  try {
    mkdirSync(join(root, 'python'));
    writeFileSync(join(root, 'Cargo.toml'), `[package]\nversion = "${crate}"\n`);
    if (python !== undefined) {
      writeFileSync(join(root, 'python/pyproject.toml'), `[project]\nversion = "${python}"\n`);
    }
    return spawnSync('python3', ['-I', '-c', script[1]], {
      cwd: root, encoding: 'utf8', timeout: 3000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given equal crate and Python versions, when the gate checks them, then it passes', () => {
  const result = runVersionCheck('1.2.3', '1.2.3');
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const python of ['1.2.2', '1.2.4', '1.2.30']) {
  test(`Given Python version ${python} and crate 1.2.3, when the gate checks them, then it fails`, () => {
    const result = runVersionCheck('1.2.3', python);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: version: python\/pyproject\.toml has /);
  });
}

test('Given no python/pyproject.toml, when the gate checks the version, then it fails', () => {
  const result = runVersionCheck('1.2.3');
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: version: cannot read python\/pyproject\.toml/);
});

// Each tool of the gate must come from the setup script or from the runner image.
const imageTools = new Set('c++ cargo cc g++ gcc go node perl podchecker prove python3 rustup'.split(' '));
const setupSources = {
  'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', mkoctfile: 'octave-dev', octave: 'octave',
  R: 'r-base', Rscript: 'r-base', perlcritic: 'libperl-critic-perl', perltidy: 'Perl-Tidy-20250105', wine: 'wine', ruff: 'ruff==',
  'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64', gofumpt: 'gofumpt@v', goimports: 'goimports@v',
  'golangci-lint': 'golangci-lint/v2/cmd/golangci-lint@v', staticcheck: 'staticcheck@v',
  tsc: 'typescript@5.9.3', eslint: 'eslint@', prettier: 'prettier@',
  mh_lint: 'miss_hit==', mh_metric: 'miss_hit==', mh_style: 'miss_hit==',
  gfortran: 'gfortran', fpm: 'fpm==', cobc: 'gnucobol',
};
const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
for (const name of tools) {
  test(`Given the setup script, when tool ${name} is checked, then the setup installs it or the image has it`, () => {
    if (imageTools.has(name)) return;
    const needle = setupSources[name];
    assert.ok(needle, `no setup source is known for tool ${name}`);
    assert.ok(setup.includes(needle), `setup does not install tool ${name}`);
  });
}
test('Given the setup script, when read, then it fixes the Perl::Tidy version used by the CI step', () => {
  const ci = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(setup, /Perl-Tidy-20250105/);
  assert.match(ci, /perltidy, v20250105/);
});

function checkWheelWorkflow(workflow) {
  const runBlocks = workflow.split(/^      - /m).filter((step) => /\bmaturin build\b/.test(step));
  assert.ok(runBlocks.length > 0, 'wheel workflow must have maturin build steps');
  for (const step of runBlocks) {
    const stage = step.indexOf('tools/python/stage_licences.sh');
    const build = step.indexOf('maturin build');
    const check = step.indexOf('tools/python/check_wheel_licences.py');
    assert.ok(stage >= 0 && stage < build, 'each maturin build step stages licence files first');
    assert.ok(check > build, 'each maturin build step checks its wheel before the step ends');
  }
}

test('Given wheels.yml, when checked, then every wheel build stages and checks licence files', () => {
  const workflow = readFileSync(new URL('./wheels.yml', import.meta.url), 'utf8');
  checkWheelWorkflow(workflow);
  const withoutStage = workflow.replace('bash tools/python/stage_licences.sh\n', '');
  assert.throws(() => checkWheelWorkflow(withoutStage), assert.AssertionError);
  const withoutCheck = workflow.replace('python tools/python/check_wheel_licences.py wheelhouse\n', '');
  assert.throws(() => checkWheelWorkflow(withoutCheck), assert.AssertionError);
});
