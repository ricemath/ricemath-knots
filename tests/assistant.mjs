// Assistant metadata checks through the source package and the installed wheel.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const environment = {
  ...process.env,
  PYTHONPATH: resolve(root, 'python'),
  PYTHONDONTWRITEBYTECODE: '1',
};
function python(executable, args, env = environment) {
  const result = spawnSync(executable, args, { cwd: root, env, encoding: 'utf8', timeout: 10000 });
  assert.equal(result.status, 0, result.stderr || String(result.error));
  return result.stdout;
}
for (const mode of ['--self-test', '']) {
  assert.match(python('python3', ['tools/check_assistant.py', 'pyrmathknots', ...mode ? [mode] : []]),
    /assistant: good, 31 functions, \d+ questions/);
}
const resource = 'from importlib.resources import files; import sys; ' +
  'sys.stdout.buffer.write(files("pyrmathknots").joinpath("assistant.json").read_bytes())';
const expected = readFileSync(resolve(root, 'docs/assistant/functions.json'), 'utf8');
assert.equal(python('python3', ['-c', resource]), expected);
const installed = { ...process.env };
const wheelPython = resolve(root, 'target/wheel-venv/bin/python');
delete installed.PYTHONPATH;
delete installed.RICEMATH_KNOTS_LIB;
assert.equal(python(wheelPython, ['-I', '-c', resource], installed), expected);
for (const mode of ['--self-test', '']) {
  assert.match(python(wheelPython, ['-I', 'tools/check_assistant.py', 'pyrmathknots', ...mode ? [mode] : []], installed),
    /assistant: good, 31 functions, \d+ questions/);
}
console.log('assistant: source and installed wheel resources match; examples, search and rejection checks pass');
