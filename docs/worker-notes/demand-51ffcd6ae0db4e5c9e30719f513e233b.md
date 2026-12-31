I will inspect the repository plan and the existing worked-example checks.
I will fix the Python doc test formatting and line-length finding within the authorized scope.
I will run focused Python lint and the relevant page/test checks, then record results here.
The page and its Rust/Python output checks already exist; the reported failure is one overlong matcher line.
I split that call into the repository's formatter layout and will run focused checks for the edited test and page.
Focused Ruff checks passed. The Python page tests passed with the gate's local package and C-library environment.
The Rust worked-example output test also passed; I am doing a final diff and status check now.
