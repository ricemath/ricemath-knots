import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = 'c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier'.split(' ');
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
      if (name !== options.missingTool) stub(name, 'exit 0');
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
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED'));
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

test('Given CI, when push or pull_request occurs, then pinned actions provision tools and run the gate in order', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /permissions:\n  contents: read\n/);
  assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n/);
  for (const line of workflow.split('\n').filter((line) => line.includes('uses:'))) {
    assert.match(line, /uses: actions\/[\w-]+@[a-f0-9]{40} # v[\d.]+$/);
  }
  let previous = -1;
  for (const step of [
    'uses: actions/checkout@',
    'rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt',
    'rustup default 1.100.1', 'uses: actions/setup-node@', 'node-version: 22',
    'uses: actions/setup-go@', "go-version: '1.26.11'", 'cache: false',
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh',
  ]) {
    const current = workflow.indexOf(step);
    assert.ok(current > previous, `workflow must include ${step} in order`);
    previous = current;
  }
});
