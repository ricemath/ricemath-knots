I will inspect the validation report and the existing lint baseline under the repository rules.
I will remove the five listed lint exceptions while preserving report output and arithmetic.
I will reduce the reported function count to the budget without expanding the task scope.
I will run focused lint checks and the configured project gate, recording the results here.
The checkout already clears all five target exceptions and workspace Clippy passes; I will inline two single-use helpers to address the remaining function-budget finding.
The three existing focused tests passed before editing. Removed Row::ints and error_matches by inlining their single uses; arithmetic and report formatting are unchanged.
Refined the reduction to remove two helpers introduced by the original change: Row::ints now calls exact directly, and boolean results reuse one. Restored the existing error_matches helper to minimize disruption.
The gate passed Rust fixture replay, no_std and C smoke checks, then staticcheck could not write its default external cache. Rerunning with XDG_CACHE_HOME in the permitted temporary directory; no repository gate change is needed.
