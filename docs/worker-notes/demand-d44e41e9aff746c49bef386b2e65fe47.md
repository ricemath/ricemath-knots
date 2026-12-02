Document the pure Go API and add executable examples from the generated fixture inputs.
Add document checks first, then keep the marked examples and output synchronized.
Change only the assigned document/example paths and this required work record.
Run focused Go tests, verify a deliberate output mismatch, and run the project gate.
Read the API, fixture inputs, existing function coverage map, and gate commands; document tests are written first.
The CodeGraph index contains zero symbols, so local source reads supply the API details.
Both document tests fail on the missing document as intended; five executable examples now use the first applicable fixture inputs.
Wrote the API mapping, exact arithmetic limits, error contract, local module setup, gate commands, and checked example blocks.
The focused race-enabled examples/document tests are running; next verify mismatch diagnostics and all project checks.
README diff contains only the requested paragraph. Applied Go formatting; checking the source-backed part descriptions and replay file list before the gate.
All five examples and both document tests pass under the race detector. A deliberate Alexander output change fails at docs/go.md:259 and was restored immediately.
The full gate is running; no implementation, fixture, dependency, or protected project files were changed.
The Go linter identified variable-path file reading in the new helper; replaced it with the repository-rooted fs.ReadFile pattern used by existing tests.
Go examples and document tests add 181 lines total; the README and authorized file scope remain unchanged.
Go lint now reports zero issues. The gate passed Rust tests, no_std, documentation, and C checks, then staticcheck failed because its default cache is read-only.
Rerunning the unchanged project gate with process-local tool caches in /tmp; no repository configuration changes are needed.
The rerun passes staticcheck, golangci-lint (zero issues), all race-enabled Go tests, and benchmarks. The gate is now checking all five cross-build targets.
The fixture input audit confirms the first matching rows; a README audit script needed its blank-line removal corrected, with no document change.
Cross builds are still running. The direct README diff confirms only the requested paragraph; git object reads are output-filtered here, so they cannot support byte-for-byte audits.
Complete: the project gate exits 0 with final line GATE GREEN, including all five cross builds and big-endian vet. Focused tests and mutation diagnostics pass; git diff --check is clean. Files are ready for launcher snapshotting.
