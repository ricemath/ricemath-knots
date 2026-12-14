import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const gate = readFileSync('tools/gate.sh', 'utf8');
const block = gate.split('# BEGIN ADA\n')[1]?.split('# END ADA')[0];
const tools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'AUnit'];

test('Given no gprbuild, when the Ada gate runs, then each step is skipped', () => {
  assert.ok(block);
  const run = spawnSync('/bin/bash', ['-c', `
set -euo pipefail
step() { :; }
command() { return 1; }
${block}
printf 'GATE GREEN\\n'
`], { encoding: 'utf8', timeout: 1000 });
  assert.equal(run.status, 0, run.stderr);
  for (const tool of tools) assert.ok(run.stdout.includes(`SKIPPED: ${tool}\n`));
  assert.ok(run.stdout.endsWith('GATE GREEN\n'));
});

test('Given a failed Ada build, when the gate runs, then it fails', () => {
  const run = spawnSync('/bin/bash', ['-c', `
set -euo pipefail
step() { :; }
command() { return 0; }
gprbuild() { return 42; }
${block}
`], { encoding: 'utf8', timeout: 1000 });
  assert.equal(run.status, 42, run.stderr);
});

test('Given Ada build paths, when configured, then outputs stay under target/ada', () => {
  for (const path of ['ada/ricemath_knots.gpr', 'ada/tests/knots_tests.gpr']) {
    const project = readFileSync(path, 'utf8');
    assert.match(project, /external\s*\(\s*"ADA_BUILD_ROOT"/);
    assert.match(project, /target\/ada/);
    for (const line of project.split('\n').filter((text) => /for (Object|Library|Exec)_Dir/.test(text))) {
      assert.match(line, /use Build_Root &/);
    }
  }
});

test('Given Cargo version, when Ada manifests and API are read, then all agree', () => {
  const version = readFileSync('Cargo.toml', 'utf8').match(/^version = "([^"]+)"/m)[1];
  for (const path of ['ada/alire.toml', 'ada/tests/alire.toml']) {
    assert.equal(readFileSync(path, 'utf8').match(/^version = "([^"]+)"/m)[1], version);
  }
  assert.equal(readFileSync('ada/src/ricemath_knots.ads', 'utf8').match(/Version\s*:\s*constant String := "([^"]+)"/)[1], version);
  assert.doesNotMatch(readFileSync('ada/alire.toml', 'utf8'), /depends-on/);
});
