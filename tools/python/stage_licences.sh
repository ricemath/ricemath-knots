#!/usr/bin/env bash
# Copy release licence files from the repository root into python/.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$root/$name" ]; then
    echo "stage_licences: missing repository-root file $name" >&2
    exit 1
  fi
done
cp -f "$root/LICENSE-MIT" "$root/LICENSE-APACHE" "$root/NOTICE" "$root/python/"
