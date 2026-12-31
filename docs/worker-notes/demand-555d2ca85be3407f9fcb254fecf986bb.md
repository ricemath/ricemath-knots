Plan: gate Unix-only test code in tests/workflows_run_to_end.rs with #[cfg(unix)] / #![cfg(unix)].
Check other tests for std::os::unix uses without cfg; fix only those.
Run focused cargo tests for changed files (not the whole gate).
Edited: cfg(unix) on PermissionsExt import and set_permissions only. Running focused test next.
Focused test: 5 passed. Committing. Not run: whole gate (refused by session rules).
