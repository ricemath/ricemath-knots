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
