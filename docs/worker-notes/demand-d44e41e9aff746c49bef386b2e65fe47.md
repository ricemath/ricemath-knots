Review attempt: reduce the reported 447 added lines below the 400-line budget.
Preserve the five examples, documentation checks, and README paragraph.
Inspect the current change, remove repetition, then run focused Go tests and the project gate.
Inspected the existing examples and checks; shortened documentation prose while preserving tables, sections, commands and marked code.
All five examples and both document tests passed with the race detector; removed redundant prose and optional usage detail to meet the overall line budget.
Mutation check rejected an altered Alexander output with its document line number; restored the document. Gate is running; trimmed optional method rows while retaining all required function/type/error mappings.
Gate passed Rust and C checks but staticcheck could not write its read-only home cache; rerunning with tool caches under ignored target/.
Complete: focused race tests passed, output-mutation check passed, README remains the single requested paragraph, and the full gate ended GATE GREEN with writable tool caches; 394 added lines including these notes.
