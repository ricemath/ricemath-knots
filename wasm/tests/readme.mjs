// Tests for the npm page wasm/js/README.md of @ricemath/knots. Packs wasm/js with `npm pack`, installs the
// tarball offline into a temporary folder (as wasm/tests/package.mjs does), runs the first Node example of
// the page there and compares its output with the comments. Run after wasm/build-npm.sh:
//   node --test wasm/tests/readme.mjs
// Node standard library and npm only; no network.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const jsDir = fileURLToPath(new URL('../js/', import.meta.url));
const readme = readFileSync(join(jsDir, 'README.md'), 'utf8');
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';

const SECTIONS = [
  '# @ricemath/knots', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
];

/** The level 1 and 2 headings outside code blocks, in order. @param {string} text */
function headings(text) {
  let fenced = false;
  return text.split('\n').filter((line) => {
    if (line.startsWith('```')) fenced = !fenced;
    return !fenced && /^##? /.test(line);
  });
}

/** Every link target: inline, reference definition, autolink, HTML attribute or bare URL. @param {string} text */
function links(text) {
  const patterns = [/\]\(\s*<?([^)\s>]*)/g, /^\s*\[[^\]]+\]:\s*<?([^\s>]+)/gm, /<([a-z][a-z0-9+.-]*:[^>\s]*)>/gi,
    /\b(?:href|src)\s*=\s*["']([^"']*)/gi, /\b(http:\/\/[^\s)>"'`]+)/g];
  return patterns.flatMap((pattern) => [...text.matchAll(pattern)].map((match) => match[1]));
}

/** Problems of the page text; each names the line or the link. @param {string} text */
function problems(text) {
  const found = text.split('\n').flatMap((line, i) =>
    line.includes('ricemath-knots-rust') ? [`line ${i + 1} names ricemath-knots-rust: ${line}`] : []);
  for (const link of links(text)) {
    if (!link.startsWith('https://')) found.push(`link does not start with https://: ${link}`);
  }
  return found;
}

test('the sections are in the required order', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('every link starts with https:// and no line names the old repository', () => {
  assert.ok(links(readme).includes('https://github.com/ricemath/ricemath-knots/blob/HEAD/docs/wasm.md'));
  assert.deepEqual(problems(readme), []);
});

test('a line that names ricemath-knots-rust fails the check and is named', () => {
  const line = 'The old name is ricemath-knots-rust.';
  const number = readme.split('\n').length;
  assert.deepEqual(problems(`${readme}${line}\n`), [`line ${number} names ricemath-knots-rust: ${line}`]);
});

test('a link that does not start with https:// fails the check', () => {
  for (const link of ['[a](docs/wasm.md)', '[a]: ../wasm.md', '<http://example.org/>', '<a href="#install">a</a>']) {
    assert.notDeepEqual(problems(link), [], link);
  }
});

test('the functions table names every member of the Functions interface', () => {
  const dts = readFileSync(join(jsDir, 'knots.d.ts'), 'utf8');
  const body = /export interface Functions \{([\s\S]*?)\n\}/.exec(dts);
  assert.ok(body, 'knots.d.ts has no Functions interface');
  const declared = [...body[1].matchAll(/^ {2}(\w+)\(/gm)].map((match) => match[1]);
  const listed = [...readme.matchAll(/^\| `(\w+)\(/gm)].map((match) => match[1]);
  assert.deepEqual(listed.sort(), declared.sort());
});

test('the first Node example runs on the built package and prints what its comments give', () => {
  const section = readme.split('\n## Example (Node)\n')[1]?.split('\n## ')[0];
  const code = /^```js\n([\s\S]*?)^```$/m.exec(section ?? '')?.[1];
  assert.ok(code, 'no js code block in "## Example (Node)"');
  assert.match(code, /\bload\(\)/);
  const logs = code.split('\n').filter((line) => line.includes('console.log('));
  const expected = logs.map((line) => {
    const comment = /; \/\/ (.+)$/.exec(line);
    assert.ok(comment, `no expected output comment on: ${line}`);
    return comment[1];
  });
  assert.ok(expected.length >= 2, 'the example prints fewer than two results');
  for (const file of ['knots.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(jsDir, file)), `wasm/js/${file} is missing: run wasm/build-npm.sh first`);
  }
  const work = mkdtempSync(join(tmpdir(), 'knots-readme-'));
  try {
    const [packed] = JSON.parse(execFileSync(npm, ['pack', '--json', '--pack-destination', work],
      { cwd: jsDir, encoding: 'utf8' }));
    writeFileSync(join(work, 'package.json'), JSON.stringify({ name: 'knots-readme-test', private: true }));
    execFileSync(npm, ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
      join(work, packed.filename)], { cwd: work, stdio: 'pipe' });
    writeFileSync(join(work, 'example.mjs'), code);
    const output = execFileSync(process.execPath, ['example.mjs'], { cwd: work, encoding: 'utf8' });
    assert.deepEqual(output.trimEnd().split('\n'), expected);
  } finally {
    rmSync(work, { recursive: true });
  }
});
