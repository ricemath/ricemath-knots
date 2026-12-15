Will update the crates.io release workflow to use the organisation token secret.
Will inspect and retain the existing workflow validation checks and add negative coverage for token placement.
Will first demonstrate the updated check rejects the existing workflow, then run focused checks and the project gate offline.
Only the release workflow, its test files, and this required work record will change.
Updated release validation and confirmed its three tests fail on the original OIDC workflow; now changed only the requested workflow lines and will verify the passing cases.
The full Node prerequisite suite passes (107 tests), including both token-placement rejection cases; the offline project gate is running.
Refined the job-level negative case to reuse the existing job env mapping; all three focused release tests pass. The gate has passed workflow checks and lint and is running Rust tests.
Rust unit and integration tests reported so far pass; the gate continues through the C wrapper tests. No further workflow changes are needed.
Default Rust, C wrapper, WebAssembly, and all 77 documentation tests passed; validation report is current. Gate continues with no_std mode.
- 2026-12-15T01:40:16Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-5b21fcdfb614452d8dce2b12c405c8e6.md.
Gate passed no_std tests, cargo doc, microcontroller builds, and 235 C smoke checks; language-binding checks are running.
Gate stopped at Go staticcheck because its default cache path is read-only. Retrying the unchanged gate with XDG_CACHE_HOME in the permitted temporary directory.
Retry with a writable temporary cache passed all 107 prerequisite tests again; workflow checks and core lint remain green.
Retry is progressing through the cached test suites with no validation failures; awaiting Go and remaining binding checks.
Writable temporary cache resolved the Go tool failure: staticcheck and golangci-lint report zero issues. Gate is running Go race tests and benchmarks.
- 2026-12-15T01:44:20Z launcher: no commit for 60 s; 518 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-5b21fcdfb614452d8dce2b12c405c8e6.md.
Go race tests and benchmarks passed; gate is checking cross-platform Go builds.
Go race tests, benchmarks, and cross builds passed. Gate now stopped at its isolated Go module copy: tar rejected the archive; investigating the local command environment without changing the gate.
System /usr/bin/git successfully lists the expected Go archive. Retrying the unchanged gate with an inherited git shell function using that binary; its only Git operations are archive and grep.
Final gate retry uses the working system Git and writable cache without changing repository configuration; cached core checks are passing again.
Final retry passed Rust suites and Go race tests, benchmarks, and static analysis; approaching the isolated-module archive step with system Git.
System Git fixed the isolated Go module check; standalone Go tests passed. Ada build, proof (11 checks), and regression tests passed; Perl checks are running.
- 2026-12-15T01:49:24Z launcher: no commit for 60 s; 823 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-5b21fcdfb614452d8dce2b12c405c8e6.md.
Perl syntax, POD, perlcritic, and perltidy checks passed. Perl tests are running with no failures reported.
Perl test suite remains active; completed distribution, braid, polynomial, Alexander, and coloring tests passed. Waiting for remaining existing tests.
Perl Dehornoy, HOMFLY-PT, and documentation tests passed; awaiting final Perl distribution checks and later binding checks.
- 2026-12-15T01:52:56Z launcher: no commit for 60 s; 1035 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-5b21fcdfb614452d8dce2b12c405c8e6.md.
All 2,982 repository Perl tests passed. Gate built the standalone archive and is replaying its distribution tests outside the repository.
Standalone Perl passed 2,299 tests; WebAssembly replay matched 2,410 fixture rows and 804 fresh rows. Python binding checks are running.
Python lint, pyo3 unit tests, editable build, and release wheel build passed; gate continues with wheel validation and replay.
- 2026-12-15T01:56:28Z launcher: no commit for 60 s; 1247 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-5b21fcdfb614452d8dce2b12c405c8e6.md.
Wheel validation passed 4 tests; Python ctypes passed 116 tests; MATLAB/Octave reported zero failures. Gate has reached Excel checks.
Excel checks passed. Gate reached XLL harness but Wine could not create its server directory under read-only /run/user/1000. Retrying with XDG_RUNTIME_DIR in permitted temporary storage.
Gate retry with writable Wine runtime is progressing; all 107 prerequisite tests and the core checks pass again. Repository changes remain limited to release workflow validation and the work record.
- 2026-12-15T01:59:30Z launcher: no commit for 60 s; 1429 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-5b21fcdfb614452d8dce2b12c405c8e6.md.
With all three environment adjustments in place, gate again passed core, Go, and Ada checks; Perl lint is progressing without failures.
Perl formatting passed again; repeated distribution and invariant tests are running without reported failures.
Perl invariant replay remains active; completed tests still pass. Awaiting the unchanged full gate.
All 2,982 repository Perl tests passed on the final retry; standalone archive replay is running and its completed cases pass.
Standalone Perl archive passed all 2,299 tests again; gate is progressing through WebAssembly and Python checks using cached builds.
Final retry passed WebAssembly replay and Python tests again; MATLAB/Excel/XLL checks are in progress.
The final retry again reached XLL with all preceding checks passing, but Wine still targets /run/user/1000 despite XDG_RUNTIME_DIR. Investigating whether gate or local Wine wrapper fixes that path.
Finished: workflow uses the organisation secret only on the guarded cargo publish step; validator preserves existing checks and rejects both misplaced-token cases. All 107 prerequisite tests pass. Full gate repeatedly passed every check through XLL build/lint, then Wine failed to create its server directory on read-only /run/user/1000 even with a temporary XDG_RUNTIME_DIR. No gate or unrelated files were changed; GATE GREEN could not be obtained in this environment.
