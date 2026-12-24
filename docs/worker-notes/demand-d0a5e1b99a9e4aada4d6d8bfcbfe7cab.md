Start: check ada/ for 9 missing functions, add them in the style of finished ones.
Plan: new generic child packages Dehornoy (5 fns) and Bracket (6 fns) in ada/src, test via exact.tsv/adequacy/burau replay in new check files. 11 fns all missing (braids_equal, jones too).
wrote Laurent_Ops (shared checked poly arithmetic)
Dehornoy+Laurent_Ops compile; committed. next: Bracket, tests, docs
fixed pre-existing docs/ada.md drift vs example (Put spec). Bracket+Dehornoy+test compile; running tests
all Ada tests pass (7/7) incl new Check_Dehornoy_Bracket; filled OUTPUT in docs/ada.md. next: gnatformat, docs, CHANGELOG
