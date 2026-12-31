Check the C number-form index and generator against the assigned task.
Implement missing generated forms and focused coverage without changing fixtures.
Run affected lint, generator, and language coverage checks; full gate belongs to factory.
All 31 index rows exclude real-number forms; add generator coverage and document exclusions rather than inventing new APIs.
Generator now checks every index row and rejects missing or excluded C forms; docs explain why all current forms are absent. Initial mw-test invocation selected zero tests; use explicit Cargo test targets next.
Coverage and page checks launched; mw-test configuration cannot select this Rust target, so run named Cargo targets directly.
Focused Cargo checks passed: number_forms 5, api_names 2, C replay 4. Page check, shared coverage (13 languages), PHP/MATLAB generator checks and Python lint passed.
Workspace clippy passed with -D warnings. Number-form complete check, keep generator, language-coverage self-test and lint-policy self-test passed; final C lint result pending.
Finished: all 11 focused Rust/C replay tests pass; fmt, workspace clippy, Ruff, C lint, lint policy, pages, generator checks and shared language coverage pass. All 31 current APIs exclude additional numeric forms. Full gate intentionally left to factory; no fixture or existing C signature changed.
