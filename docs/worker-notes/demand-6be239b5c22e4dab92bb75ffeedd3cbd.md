Plan: port src/dehornoy.rs (handle_reduce, is_trivial_braid, braids_equal, sigma_compare, burau_matrix) to blood/knots/dehornoy.blood.
Add dehornoy_tests.blood, examples/blood_table/dehornoy.rs cases, and replay lines in blood/check/.
Follow the homfly layout (examples/blood_table/homfly.rs, blood/check/replay.blood).
- start: reading existing homfly wiring.
- dehornoy.blood, tests, table dehornoy.rs, replay dispatch written; replay of 1414 lines passes. Next: blood test/lint, cargo fmt/clippy, commit.
- final: blood test 67/67, replay 1414 lines OK, clippy/fmt clean, check_blood.sh OK. Done.
