Implement the part 1 C ABI as a thin boundary over the existing exact core functions.
Read the plan and repository rules before changing implementation files.
Write boundary tests first, preserve the specified layouts and error positions, and avoid allocation.
Validate focused tests, the host no_std rlib build, and the declared gate; leave git writes to the launcher.
Tests were written before the crate existed; the focused command failed with package not found. Added the boundary implementation and workspace member; next compile and lint.
Focused tests passed; clippy identified const MSRV and test complexity issues. Replaced const slice access with splitting and separated unsafe test calls; finishing lint fixes before the gate.
The host no_std rlib build passed. The gate has passed formatting, clippy and lint checks and is running workspace tests; added a focused panic-status test and kept the row within its line limit.
Complete: seven C API tests pass, host no_std rlib compilation passes, and the final tools/gate.sh exits 0 with GATE GREEN. Exact root-file changes verified against the base; no lint exceptions or git writes were needed.
