#!/usr/bin/env bash
# Blood: the native port in blood/ is checked, tested, linted and replayed against the Rust table.
set -euo pipefail

step "Blood: native checks, tests, lint and replay of the Rust table (blood/)"
# require_tool only tests that the tool is on PATH; a missing tool prints its name and stops the gate.
require_tool blood

bash tools/check_blood.sh blood Cargo.toml
for ignored in blood/.blood/x blood/knots/.blood/x blood/check/.blood/x blood/bench/.blood/x; do
  git check-ignore -q "$ignored" || { echo "Blood: $ignored is not ignored" >&2; exit 1; }
done

rm -rf target/blood
mkdir -p target/blood/work
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
tar -C blood --exclude=.blood -cf - . | tar -C target/blood/work -xf -
blood_run() { (cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@"); }

blood_run check
# The benchmarks of blood/bench/ are compiled here only: none runs and no time is compared.
blood_run check bench
blood_run lint

wanted=$(grep -rhE '^[[:space:]]*test "' blood --include='*.blood' | wc -l)
wanted=$((wanted + 0))
if [ "$wanted" -eq 0 ]; then echo "Blood: the sources have no test" >&2; exit 1; fi
result=$(blood_run test)
printf '%s\n' "$result"
if printf '%s\n' "$result" | grep -Eq 'cached'; then echo "Blood: cached test results" >&2; exit 1; fi
printf '%s\n' "$result" | grep -Eq \
  "picked=$wanted executed=$wanted passed=$wanted failed=0 skipped=0 refused=0( |$)" \
  || { echo "Blood: the test counts are not picked=executed=passed=$wanted with no failure, skip or refusal" >&2; exit 1; }

blood_run build check.main -o "$PWD/target/blood/check"
lines=$(wc -l < target/blood/table.tsv)
lines=$((lines + 0))
replay=$(target/blood/check target/blood/table.tsv)
printf '%s\n' "$replay"
[ "$replay" = "compared $lines lines" ] || { echo "Blood: the replay did not compare every table line" >&2; exit 1; }

# Every public name of src/ is in blood/knots/ or on the line `Not in this language:` of the page.
python3 -I tools/check_blood_names.py

# The example of blood/example/ is built and run; its code and output must be on the page.
blood_run build example.main -o "$PWD/target/blood/example"
target/blood/example > target/blood/example.out
python3 -I - blood/README.md blood/example/example.blood target/blood/example.out <<'PAGECHECK'
import re, sys
page = open(sys.argv[1], encoding="utf-8").read()
code = open(sys.argv[2], encoding="utf-8").read().rstrip()
out = open(sys.argv[3], encoding="utf-8").read().rstrip()
blocks = {}
for kind, body in re.findall(r"```(blood|text)\n(.*?)```", page, re.DOTALL):
    blocks.setdefault(kind, body)
if blocks.get("blood", "").rstrip() != code:
    sys.exit("Blood: blood/README.md does not show blood/example/example.blood")
if blocks.get("text", "").rstrip() != out:
    sys.exit("Blood: blood/README.md does not show the output of the example")
PAGECHECK

# Three variants of the table must fail: a removed line, a repeated line, a changed bit.
sed 5d target/blood/table.tsv > target/blood/removed.tsv
{ cat target/blood/table.tsv; sed -n 5p target/blood/table.tsv; } > target/blood/repeated.tsv
sed '5s/0$/1/' target/blood/table.tsv > target/blood/changed.tsv
cmp -s target/blood/table.tsv target/blood/changed.tsv && { echo "Blood: the changed table is the original" >&2; exit 1; }
for variant in removed repeated changed; do
  if out=$(target/blood/check "target/blood/$variant.tsv" 2>&1 >/dev/null); then
    echo "Blood: the $variant table was accepted" >&2
    exit 1
  fi
  printf '%s\n' "$out" | grep -q '^ERROR: the Blood functions and the table' \
    || { echo "Blood: the $variant table failed without the ERROR line" >&2; exit 1; }
done
echo "Blood: $lines table lines compared, 3 bad tables refused"
