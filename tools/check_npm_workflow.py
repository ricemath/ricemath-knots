"""Check .github/workflows/npm.yml: npm publishes only from a tag npm-v<version>.

The publish job must use environment npm. Standard library only. The check reads the file
line by line (no YAML parser).
Usage:
  python3 tools/check_npm_workflow.py FILE    exit 0 when the file passes, 1 otherwise
  python3 tools/check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

ENV_NPM = re.compile(r"^    environment:\s*(npm)?\s*$")
ENV_NAME_NPM = re.compile(r"^      name:\s*npm\s*$")
JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
IF_TAG = "github.ref_type == 'tag'"
IF_PREFIX = "startsWith(github.ref_name, 'npm-v')"
PUBLISH = re.compile(r"\bnpm publish\b")
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
SHA_END = re.compile(r"@[0-9a-fA-F]{40}$")
NPM_VERSION = re.compile(r"\bnpm@([0-9][0-9.]*)")
DISPATCH = re.compile(r"^  workflow_dispatch:\s*$", re.MULTILINE)
TAGS = re.compile(r"^\s*tags:")
JOB_IF = re.compile(r"^    if:")


def jobs(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return (name, first_line, end_line) for each job under the top-level jobs: key."""
    try:
        start = lines.index("jobs:")
    except ValueError:
        return []
    headers = [i for i in range(start + 1, len(lines)) if JOB_HEADER.match(lines[i])]
    out = []
    for k, first in enumerate(headers):
        end = headers[k + 1] if k + 1 < len(headers) else len(lines)
        for j in range(first + 1, end):
            if re.match(r"^\S", lines[j]):
                end = j
                break
        match = JOB_HEADER.match(lines[first])
        if match is not None:
            out.append((match.group(1), first, end))
    return out


def job_of(job_list: list[tuple[str, int, int]], index: int) -> tuple[str, int, int] | None:
    """Return the job that holds the line at index, or None."""
    for name, first, end in job_list:
        if first <= index < end:
            return name, first, end
    return None


def npm_version_ok(version: str) -> bool:
    """Return True for an exact npm 11.x.y that is 11.5.1 or later."""
    parts = version.split(".")
    if len(parts) != 3 or parts[0] != "11" or not all(p.isdigit() for p in parts):
        return False
    return (int(parts[1]), int(parts[2])) >= (5, 1)


def tag_error(line: str) -> str | None:
    """Return a rule text when a tags: line is not the npm-v* pattern, else None."""
    if "'npm-v*'" in line or '"npm-v*"' in line:
        return None
    return "tag pattern is not npm-v*"


def publish_error(
    lines: list[str], job_list: list[tuple[str, int, int]], index: int
) -> str | None:
    """Return a rule text when a publish line without --dry-run is not guarded, else None."""
    job = job_of(job_list, index)
    if job is None:
        return "npm publish is outside any job"
    name, first, end = job
    body = lines[first:end]
    if not any(ENV_NPM.match(b) or ENV_NAME_NPM.match(b) for b in body):
        return f"publish job {name} has no environment: npm"
    if_line = next((b for b in body if JOB_IF.match(b)), "")
    if IF_TAG not in if_line or IF_PREFIX not in if_line:
        return (
            "npm publish without --dry-run can run on workflow_dispatch "
            "(job if: must require github.ref_type == 'tag' and an npm-v tag)"
        )
    return None


def line_rule(lines: list[str], job_list: list[tuple[str, int, int]], index: int) -> str | None:
    """Return the first rule that line index breaks, or None."""
    line = lines[index]
    if TAGS.match(line):
        tag_rule = tag_error(line)
        if tag_rule:
            return tag_rule
    match = USES.match(line)
    if match and not SHA_END.search(match.group(1)):
        return "action is not pinned by a 40-character commit sha"
    if PUBLISH.search(line) and not line.lstrip().startswith("#") and "--dry-run" not in line:
        publish_rule = publish_error(lines, job_list, index)
        if publish_rule:
            return publish_rule
    for version in NPM_VERSION.finditer(line):
        if not npm_version_ok(version.group(1)):
            return "npm version must be an exact 11.x.y, 11.5.1 or later"
    return None


def file_rules(lines: list[str], text: str) -> list[str]:
    """Return the rules that look at the whole file."""
    rules = []
    if not any(TAGS.match(line) for line in lines):
        rules.append("no tag trigger (tags: npm-v*)")
    if not DISPATCH.search(text):
        rules.append("no workflow_dispatch trigger")
    if "npm publish --dry-run" not in text:
        rules.append("no manual dry run (npm publish --dry-run)")
    if "npm-v${version}" not in text or "package.json" not in text:
        rules.append("tag/version check missing (npm-v plus package.json version)")
    return rules


def check(path: str, text: str) -> list[str]:
    """Return a list of 'file:line: rule' strings. An empty list means the file passes."""
    lines = text.split("\n")
    job_list = jobs(lines)
    errors = []
    for index in range(len(lines)):
        rule = line_rule(lines, job_list, index)
        if rule:
            errors.append(f"{path}:{index + 1}: {rule}")
    errors.extend(f"{path}:1: {rule}" for rule in file_rules(lines, text))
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


def self_test() -> int:
    """Run the good file and each failure case; return 0 when all pass."""
    path = "self-test"
    failures = []
    good_errors = check(path, GOOD)
    if good_errors:
        failures.append("good file failed: " + "; ".join(good_errors))

    checkout = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683"
    PUBLISH_IF = "github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')"
    cases = {
        "dispatch publish": (
            GOOD.replace(f"    if: {PUBLISH_IF}\n", ""),
            "workflow_dispatch",
        ),
        "no environment": (GOOD.replace("    environment: npm\n", ""), "has no environment: npm"),
        "tag pattern": (
            GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern is not npm-v*",
        ),
        "no tag/version check": (
            GOOD.replace("npm-v${version}", "v${version}").replace(
                "require('./wasm/js/package.json')", "require('x')"
            ),
            "tag/version check missing",
        ),
        "unpinned action": (GOOD.replace(checkout, "actions/checkout@v4"), "not pinned"),
        "bare npm@11": (GOOD.replace("npm@11.5.1", "npm@11"), "npm version must be"),
    }
    for name, (text, expect) in cases.items():
        found = check(path, text)
        if not any(expect in e for e in found) or not any(re.search(r":\d+: ", e) for e in found):
            failures.append(f"{name}: expected a failure containing {expect!r}, got {found}")
    if failures:
        for failure in failures:
            print("self-test FAILED: " + failure, file=sys.stderr)
        return 1
    print("self-test ok: good file passes, each failure case is caught")
    return 0


def main(argv: list[str]) -> int:
    """Check the file named in argv, or run the self-test."""
    if len(argv) == 2 and argv[1] == "--self-test":
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    errors = check(argv[1], Path(argv[1]).read_text(encoding="utf-8"))
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
