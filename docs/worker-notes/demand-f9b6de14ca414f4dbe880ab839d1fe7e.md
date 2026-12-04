Investigate the gate failure caused by the missing Windows Rust target.
Read repository rules and CI configuration, then make the smallest authorized fix.
Validate with focused checks and the declared gate; record any environment limitation.
The reported target is installed locally; the baseline gate passed prerequisites. The toolchain manifest omits all gate targets, so add a regression before declaring them there.
