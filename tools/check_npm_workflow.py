#!/usr/bin/env python3
"""Check .github/workflows/npm.yml: npm publishes only from a tag npm-v<version>, in environment npm.

Standard library only. The check reads the file line by line (no YAML parser).
Usage:
  python3 tools/check_npm_workflow.py FILE    exit 0 when the file passes, 1 otherwise
  python3 tools/check_npm_workflow.py --self-test
"""
import re
import sys

ENV_NPM = re.compile(r'^    environment:\s*(npm)?\s*$')
ENV_NAME_NPM = re.compile(r'^      name:\s*npm\s*$')
JOB_HEADER = re.compile(r'^  ([A-Za-z0-9_-]+):\s*$')
IF_TAG = "github.ref_type == 'tag'"
IF_PREFIX = "startsWith(github.ref_name, 'npm-v')"
PUBLISH = re.compile(r'\bnpm publish\b')
USES = re.compile(r'^\s*(?:-\s*)?uses:\s*(\S+)')
SHA_END = re.compile(r'@[0-9a-fA-F]{40}$')
NPM_VERSION = re.compile(r'\bnpm@([0-9][0-9.]*)')


def jobs(lines):
    """Return (name, first_line, end_line) for each job under the top-level jobs: key."""
    try:
        start = lines.index('jobs:')
    except ValueError:
        return []
    headers = [i for i in range(start + 1, len(lines)) if JOB_HEADER.match(lines[i])]
    out = []
    for k, first in enumerate(headers):
        end = headers[k + 1] if k + 1 < len(headers) else len(lines)
        for j in range(first + 1, end):
            if re.match(r'^\S', lines[j]):
                end = j
                break
        out.append((JOB_HEADER.match(lines[first]).group(1), first, end))
    return out


def job_of(job_list, index):
    for name, first, end in job_list:
        if first <= index < end:
            return name, first, end
    return None


def check(path, text):
    """Return a list of 'file:line: rule' strings. An empty list means the file passes."""
    lines = text.split('\n')
    errors = []

    def err(index, rule):
        errors.append(f'{path}:{index + 1}: {rule}')

    job_list = jobs(lines)
    has_tag_line = False
    for i, line in enumerate(lines):
        if re.match(r'^\s*tags:', line):
            has_tag_line = True
            if "'npm-v*'" not in line and '"npm-v*"' not in line:
                err(i, 'tag pattern is not npm-v*')
        m = USES.match(line)
        if m and not SHA_END.search(m.group(1)):
            err(i, 'action is not pinned by a 40-character commit sha')
        if PUBLISH.search(line) and not line.lstrip().startswith('#') and '--dry-run' not in line:
            job = job_of(job_list, i)
            if job is None:
                err(i, 'npm publish is outside any job')
                continue
            name, first, end = job
            body = lines[first:end]
            if not any(ENV_NPM.match(b) or ENV_NAME_NPM.match(b) for b in body):
                err(i, f'publish job {name} has no environment: npm')
            if_line = next((b for b in body if re.match(r'^    if:', b)), '')
            if IF_TAG not in if_line or IF_PREFIX not in if_line:
                err(i, 'npm publish without --dry-run can run on workflow_dispatch '
                       "(job if: must require github.ref_type == 'tag' and an npm-v tag)")
        for match in NPM_VERSION.finditer(line):
            parts = match.group(1).split('.')
            ok = len(parts) == 3 and parts[0] == '11' and parts[1].isdigit() and parts[2].isdigit() \
                and (int(parts[1]) > 5 or (int(parts[1]) == 5 and int(parts[2]) >= 1))
            if not ok:
                err(i, 'npm version must be an exact 11.x.y, 11.5.1 or later')
    if not has_tag_line:
        errors.append(f'{path}:1: no tag trigger (tags: npm-v*)')
    if not re.search(r'^  workflow_dispatch:\s*$', text, re.M):
        errors.append(f'{path}:1: no workflow_dispatch trigger')
    if not re.search(r'npm publish --dry-run', text):
        errors.append(f'{path}:1: no manual dry run (npm publish --dry-run)')
    if 'npm-v${version}' not in text or 'package.json' not in text:
        errors.append(f'{path}:1: tag/version check missing (npm-v plus package.json version)')
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: npm 11.5.1
        run: npm install -g npm@11.5.1
      - name: Check the tag
        if: github.ref_type == 'tag'
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          echo "npm-v${version}"
      - name: Manual run only, dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test():
    path = 'self-test'
    failures = []
    good_errors = check(path, GOOD)
    if good_errors:
        failures.append('good file failed: ' + '; '.join(good_errors))

    cases = {
        'dispatch publish': (
            GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", '')
                .replace("    environment: npm\n", ''),
            'workflow_dispatch'),
        'no environment': (GOOD.replace('    environment: npm\n', ''), 'has no environment: npm'),
        'tag pattern': (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), 'tag pattern is not npm-v*'),
        'no tag/version check': (GOOD.replace('npm-v${version}', 'v${version}')
                                     .replace("require('./wasm/js/package.json')", "require('x')"),
                                 'tag/version check missing'),
        'unpinned action': (GOOD.replace('actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683',
                                         'actions/checkout@v4'), 'not pinned'),
        'bare npm@11': (GOOD.replace('npm@11.5.1', 'npm@11'), 'npm version must be'),
    }
    for name, (text, expect) in cases.items():
        found = check(path, text)
        if not any(expect in e for e in found) or not any(re.search(r':\d+: ', e) for e in found):
            failures.append(f'{name}: expected a failure containing {expect!r}, got {found}')
    if failures:
        for f in failures:
            print('self-test FAILED: ' + f, file=sys.stderr)
        return 1
    print('self-test ok: good file passes, each failure case is caught')
    return 0


def main(argv):
    if len(argv) == 2 and argv[1] == '--self-test':
        return self_test()
    if len(argv) != 2:
        print('usage: check_npm_workflow.py FILE | --self-test', file=sys.stderr)
        return 2
    with open(argv[1], encoding='utf-8') as handle:
        text = handle.read()
    errors = check(argv[1], text)
    for e in errors:
        print(e, file=sys.stderr)
    return 1 if errors else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
