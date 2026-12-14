#!/usr/bin/env bash
# Keep all Ada build products under target/ada.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }

# ADA STEPS BEGIN
export ADA_BUILD_ROOT="$PWD/target/ada"
step "Ada: build with warnings as errors"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -p -j2 -P ada/ricemath_knots.gpr
else
  echo "SKIPPED: gprbuild"
fi

step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check --no-project ada/src/*.ads ada/src/*.adb ada/tests/*.adb
else
  echo "SKIPPED: gnatformat"
fi

step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  gnatcheck -P ada/ricemath_knots.gpr -U -o "$ADA_BUILD_ROOT/gnatcheck.out" -rules -from=ada/gnatcheck.rules
else
  echo "SKIPPED: gnatcheck"
fi

step "Ada: SPARK silver proof, level 2"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_knots.gpr -j2 --level=2 --mode=silver --checks-as-errors=on --no-subprojects -U
else
  echo "SKIPPED: gnatprove"
fi

step "Ada: AUnit tests for Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1; then
  if gprls -P ada/ricemath_knots.gpr -XADA_TESTS=true --implicit-with=aunit -s >/dev/null 2>&1; then
    gprbuild -p -j2 -P ada/ricemath_knots.gpr -XADA_TESTS=true --implicit-with=aunit
    "$ADA_BUILD_ROOT/bin/run_tests"
  else
    echo "SKIPPED: AUnit"
  fi
else
  echo "SKIPPED: AUnit"
fi
# ADA STEPS END

step "Ada: gate regression tests"
node --input-type=module <<'JSADA'
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync, readdirSync } from 'node:fs';
import test from 'node:test';

const block = readFileSync('ada/gate.sh', 'utf8')
  .split('# ADA STEPS BEGIN\n')[1].split('# ADA STEPS END')[0];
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
  for (const path of ['ada/ricemath_knots.gpr']) {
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
  for (const path of ['ada/alire.toml']) {
    assert.equal(readFileSync(path, 'utf8').match(/^version = "([^"]+)"/m)[1], version);
  }
  assert.equal(readFileSync('ada/src/ricemath_knots.ads', 'utf8').match(/Version\s*:\s*constant String := "([^"]+)"/)[1], version);
  assert.doesNotMatch(readFileSync('ada/alire.toml', 'utf8'), /depends-on/);
});

test('Given Rust constants, when Ada declarations are read, then every value agrees', () => {
  const ada = readFileSync('ada/src/ricemath_knots.ads', 'utf8');
  const values = new Map([...ada.matchAll(/(\w+)\s*:\s*constant := (-?\d+);/g)]
    .map((match) => [match[1].toUpperCase(), Number(match[2])]));
  for (const module of ['pd', 'braid', 'poly', 'alexander', 'bracket', 'homfly', 'dehornoy']) {
    const rust = readFileSync(`src/${module}.rs`, 'utf8');
    for (const match of rust.matchAll(/^pub const (\w+): \w+ = (-?\d+);/gm)) {
      assert.equal(values.get(match[1]), Number(match[2]), match[1]);
      values.delete(match[1]);
    }
  }
  assert.equal(values.size, 0, 'Ada must have no unmatched numeric constants');
});

test('Given a completed Ada build, when the source tree is read, then it has no build products', () => {
  for (const path of readdirSync('ada', { recursive: true })) {
    assert.doesNotMatch(path, /\.(?:o|ali|a|lexch|bexch|cgpr|out|spark|xml)$/);
  }
});
JSADA
