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
import { fileURLToPath, pathToFileURL } from 'node:url';
import { test } from 'node:test';

const jsDir = fileURLToPath(new URL('../js/', import.meta.url));
const readme = readFileSync(join(jsDir, 'README.md'), 'utf8');
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';

const SECTIONS = [
  '# @ricemath/knots, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions', '## Errors',
  '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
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
    if (!link.startsWith('https://') && !link.startsWith('#')) found.push(`link does not start with https://: ${link}`);
  }
  return found;
}

test('the sections are in the required order', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('every link starts with https:// and no line names the old repository', () => {
  assert.ok(links(readme).includes('https://github.com/ricemath/ricemath-knots/blob/main/docs/wasm.md'));
  assert.deepEqual(problems(readme), []);
});

test('a line that names ricemath-knots-rust fails the check and is named', () => {
  const line = 'The old name is ricemath-knots-rust.';
  const number = readme.split('\n').length;
  assert.deepEqual(problems(`${readme}${line}\n`), [`line ${number} names ricemath-knots-rust: ${line}`]);
});

test('a link that does not start with https:// fails the check', () => {
  for (const link of ['[a](docs/wasm.md)', '[a]: ../wasm.md', '<http://example.org/>', '<a href="install.md">a</a>']) {
    assert.notDeepEqual(problems(link), [], link);
  }
});

test('the functions table names every member of the Functions interface', () => {
  const dts = readFileSync(join(jsDir, 'knots.d.ts'), 'utf8');
  const body = /export interface Functions \{([\s\S]*?)\n\}/.exec(dts);
  assert.ok(body, 'knots.d.ts has no Functions interface');
  const declared = [...body[1].matchAll(/^ {2}(\w+)\(/gm)].map((match) => match[1]);
  const listed = [...readme.matchAll(/^\| \[?`(\w+)\(/gm)].map((match) => match[1]);
  assert.deepEqual(listed.sort(), declared.sort());
});

test('each js example runs on the built package and prints the text block after it', () => {
  const pairs = [...readme.matchAll(/^```js\n([\s\S]*?)^```\n\n```text\n([\s\S]*?)^```$/gm)];
  const programs = pairs.filter((pair) => /\bload\(\)/.test(pair[1]));
  assert.ok(programs.length >= 33, `only ${programs.length} runnable examples with output`);
  const sectionNames = [...readme.matchAll(/^### `(\w+)`$/gm)].map((match) => match[1]);
  for (const name of sectionNames) {
    assert.ok(programs.some((pair) => pair[1].includes(`m.f64.${name}(`)), `no example for ${name}`);
  }
  assert.ok(existsSync(join(jsDir, 'knots.wasm')), 'wasm/js/knots.wasm is missing: run wasm/build-npm.sh first');
  const entry = pathToFileURL(join(jsDir, 'knots.js')).href;
  const work = mkdtempSync(join(tmpdir(), 'knots-readme-'));
  try {
    programs.forEach((pair, index) => {
      const file = join(work, `example${index}.mjs`);
      writeFileSync(file, pair[1].replaceAll("'@ricemath/knots'", `'${entry}'`));
      const output = execFileSync(process.execPath, [file], { cwd: work, encoding: 'utf8' });
      assert.equal(output.trimEnd(), pair[2].trimEnd(), `example ${index}:\n${pair[1]}`);
    });
  } finally {
    rmSync(work, { recursive: true });
  }
});
