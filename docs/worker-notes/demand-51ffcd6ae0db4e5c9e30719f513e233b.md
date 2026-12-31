I will inspect the existing Rust example harness and available public APIs.
I will add the worked examples page and link it from README.
I will wire the page into the existing executable example test, including expected-output checks.
I will run focused documentation tests and formatting checks without running the full gate.
The page and README link are written; the existing test harness has a page-output runner now.
Next I am checking test target names and running the focused Rust docs test, then I will correct any API or output mismatch.
The Python check first found a tuple-versus-list display difference; the page now formats coefficients as a list.
Rust documentation tests pass (48), and focused Python page tests pass (4); I am doing final lint and diff checks.
Final checks are clean: Rust doc examples, Python example-output checks, formatting, clippy, and whitespace checks passed.
The whole gate was intentionally left to the factory as required by the session budget; no further changes are needed here.
