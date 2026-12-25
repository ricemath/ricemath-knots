// Checks the platform workflow contract without starting a workflow.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

const read = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');

test('Given local workflows, when checked, then actions are pinned and no external workflow is used', () => {
  for (const name of readdirSync(new URL('.', import.meta.url)).filter((name) => /\.ya?ml$/.test(name))) {
    for (const line of read(name).split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
      assert.doesNotMatch(line, /\.github\/workflows\//);
      assert.match(line, /@[a-f0-9]{40}(?:\s|$)/);
    }
  }
});

test('Given the platform templates, when configured, then the local jobs use this library', () => {
  for (const name of ['release-ci.yml', 'c-release.yml']) {
    const source = read(`../../docs/sources/ci-template/${name}`)
      .replaceAll('ricemath-roots', 'ricemath-knots')
      .replaceAll('ricemath_roots', 'ricemath_knots')
      .replaceAll('pyrmathroots', 'pyrmathknots')
      .replaceAll('LIB_REPLAY_EXAMPLE: catalog_results', 'LIB_REPLAY_EXAMPLE: fixture_results');
    // c-release.yml adds Windows ARM64 and processor level archives to the template.
    if (name === 'release-ci.yml') assert.equal(read(name), source);
    else for (const line of source.split('\n').filter((l) => /^  LIB_(CAPI|HEADER)/.test(l))) assert.ok(read(name).includes(`${line}\n`), line);
  }
  const release = read('release-ci.yml');
  for (const job of ['native', 'musl', 'emulated']) assert.ok(release.includes(`\n  ${job}:\n`));
  assert.match(release, /LIB_CRATE: ricemath-knots\n/);
  assert.match(release, /LIB_CAPI_FILE: ricemath_knots_capi\n/);
  assert.match(read('c-release.yml'), /LIB_HEADER: ricemath_knots.h\n/);
  for (const name of ['release-ci.yml', 'wheels.yml', 'c-release.yml']) {
    assert.doesNotMatch(read(name), /ricemath.roots|pyrmathroots|catalog/);
    assert.match(read(name), /GIT_CONFIG_VALUE_1: lf/);
  }
});

test('Given wheel builds, when replayed, then each platform uses the installed knots wheel', () => {
  const wheels = read('wheels.yml');
  const source = read('../../docs/sources/ci-template/wheels.yml');
  const matrix = (text) => text.split('        include:\n')[1].split('    steps:\n')[0];
  assert.equal(matrix(wheels), matrix(source));
  assert.match(wheels, /manylinux2014_i686/);
  assert.match(wheels, /musllinux_1_2_aarch64/);
  assert.match(wheels, /windows-11-arm/);
  assert.equal(wheels.match(/python\/tests\/test_replay.py/g)?.length, 3);
  assert.equal(wheels.match(/RICEMATH_KNOTS_REPLAY_LAYER=/g)?.length, 3);
  assert.match(wheels, /RICEMATH_KNOTS_REPLAY_LAYER="\$LIB_PYTHON_PACKAGE\._native_pyo3"/);
  assert.doesNotMatch(wheels, /--features catalog|wheel_replay.py|catalog_results/);
  assert.match(wheels, /url: https:\/\/pypi.org\/p\/pyrmathknots/);
});

test('Given all workflows, when scanned, then retired runners and native CPU flags are absent', () => {
  for (const name of readdirSync(new URL('.', import.meta.url)).filter((name) => /\.ya?ml$/.test(name))) {
    assert.doesNotMatch(read(name), /\bmacos-1[34]\b|-march=native|target-cpu=native/);
  }
});

test('Given the template guide, when adapted, then it records the knots configuration', () => {
  const doc = read('../../docs/ci-template.md');
  for (const value of [
    'ricemath-knots', 'ricemath-knots-capi', 'ricemath_knots_capi',
    'ricemath_knots.h', 'ricemath-knots-wasm', 'pyrmathknots', 'fixture_results',
  ]) assert.ok(doc.includes(`\`${value}\``), `missing configuration value ${value}`);
  assert.doesNotMatch(doc, /ricemath.roots|pyrmathroots|catalog_results/);
});
