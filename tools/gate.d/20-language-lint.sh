# Standalone language lint runs without building the C library.
step "language lint and selection regression tests"
sh tools/lint.sh --all
nice -n 10 cargo test --offline --locked -j 2 --test lint_script
