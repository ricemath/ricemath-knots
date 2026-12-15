Port the HOMFLY and move modules to Ada using the Rust definitions and existing Ada conventions.
Write focused tests first, including fixture replay and error coverage.
Keep changes within ada/ and the required worker note, with at most 400 added implementation and test lines.
Run the focused Ada tests and the repository gate; record any remaining scope explicitly.
The Ada constructors exist, but switching and smoothing are missing; port these shared prerequisites first, then moves within the 400-line budget.
