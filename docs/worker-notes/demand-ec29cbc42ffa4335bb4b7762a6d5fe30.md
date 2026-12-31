I will inspect the existing worked examples implementation and retained review finding.
I will restore any out-of-scope manifest edit and adapt the test to the packaged-crate guard.
I will run the focused Rust documentation example test and formatting checks.
I will report the exact checks and remaining gate status.
Restored Cargo.toml to the review-requested base content and changed the test to runtime loading with the packaged-crate guard.
Next I will run the focused example test and Rust formatting check.
The first focused test compile caught an unused qualification; I replaced it with the imported fs name.
The packaged test passed with the page absent; I confirmed a temporary wrong expected result makes the focused test fail and restored the page.
Page-specific script paths named by the task are absent, so the Rust executable example test is the available check.
The Python page test change was already in the task head and directly checks all documented Python blocks, so I retained it.
Moved the README link below the Install heading and matched the full GitHub link convention used for docs pages.
Final focused Rust test, packaged-crate test, rustfmt check, and diff whitespace check pass; no whole gate was run because this session explicitly forbids it.
