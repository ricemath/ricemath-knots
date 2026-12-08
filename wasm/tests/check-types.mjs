// Checks that wasm/js/knots.d.ts names what wasm/js/knots.js exports, and that package.json is private.
// Usage: node wasm/tests/check-types.mjs <module.wasm>. Node standard library only.
import { readFileSync } from 'node:fs';

const js = new URL('../js/', import.meta.url);
const source = readFileSync(new URL('knots.js', js), 'utf8');
const declarations = readFileSync(new URL('knots.d.ts', js), 'utf8');
const pkg = JSON.parse(readFileSync(new URL('package.json', js), 'utf8'));
const wasmPath = process.argv[2];
/** @type {string[]} */
const problems = [];
const sorted = (/** @type {Iterable<string>} */ names) => [...new Set(names)].sort();
const names = (/** @type {string} */ text, /** @type {RegExp} */ pattern) => sorted([...text.matchAll(pattern)].map((x) => x[1]));
/** @param {string} what @param {string[]} a @param {string[]} b */
function same(what, a, b) {
  const missing = a.filter((x) => !b.includes(x)), extra = b.filter((x) => !a.includes(x));
  if (missing.length + extra.length > 0) problems.push(`${what}: only in the first ${JSON.stringify(missing)}, only in the second ${JSON.stringify(extra)}`);
}

if (/^export\s*(\{|default\b)/m.test(source)) problems.push('knots.js uses `export {` or `export default`');
const namespace = await import(new URL('knots.js', js).href);
const exported = sorted(Object.keys(namespace));
same('value exports of knots.js and Object.keys(import)', names(source, /^export\s+(?:async\s+)?(?:const|let|var|function|class)\s+([A-Za-z_$][\w$]*)/gm), exported);
same('value exports of knots.js and knots.d.ts', exported, names(declarations, /^export\s+(?:declare\s+)?(?:const|let|var|function|class)\s+([A-Za-z_$][\w$]*)/gm));

const block = /export interface Functions \{([\s\S]*?)^\}/m.exec(declarations);
if (!block) problems.push('knots.d.ts has no interface Functions');
else if (wasmPath) {
  const m = await namespace.load(readFileSync(wasmPath));
  same('Functions of knots.d.ts and Object.keys(m.f64)', names(block[1], /^\s+([A-Za-z_$][\w$]*)\s*\(/gm), sorted(Object.keys(m.f64)));
}
if (pkg.private !== undefined) problems.push('package.json has "private"; the npm package is public');
if (pkg.publishConfig?.access !== 'public') problems.push('package.json publishConfig.access is not "public"');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (pkg[key] !== undefined) problems.push(`package.json has ${key}`);
}

if (problems.length > 0) {
  for (const p of problems) console.error(p);
  process.exit(1);
}
console.log(`types check: ${exported.length} value exports, ${wasmPath ? 'Functions equal Object.keys(m.f64)' : 'no module given'}, package.json public with no dependencies`);
