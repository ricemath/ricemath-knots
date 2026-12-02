Implement the part 1 C ABI as a thin boundary over the existing exact core functions.
Read the plan and repository rules before changing implementation files.
Write boundary tests first, preserve the specified layouts and error positions, and avoid allocation.
Validate focused tests, the host no_std rlib build, and the declared gate; leave git writes to the launcher.
