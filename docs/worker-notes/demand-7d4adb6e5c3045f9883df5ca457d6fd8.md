I will document the crate's implemented public API and exact validation evidence.
I will rewrite README.md, update package search metadata, and add docs/metadata.toml.
I will copy each Rust README example into a public-API integration test.
I will run the focused documentation tests and the configured project gate.
Read the root exports, specifications and report: 20 functions, exact integers, no bindings; guide pages are planned by later rows.
- 2026-12-01T15:41:14Z launcher: no commit for 61 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-7d4adb6e5c3045f9883df5ca457d6fd8.md, tests/doc_examples.rs.
The README/example synchronization test failed against the old README as intended; rewrote it with the tested ten-line quick start, all 20 functions, limits, validation and recorded citations.
Added repository search metadata and shortened the Cargo description; using the report's 425 X rows rather than the older PLAN count.
The executable README example and exact-body check pass. Added an index-completeness test derived from src/lib.rs re-exports; checking formatting, metadata bounds and the full gate next.
Metadata bounds pass (200/318 description characters, 20 topics, 18 phrases). Gate caught a format_collect lint in the new example check; replaced it with direct string appends and rerun the gate.
Gate now passes fixture integrity, spec consistency, formatting and all lint checks; the Rust suite is running. No implementation, fixture, dependency or publishing controls were changed.
Complete: all four documentation tests pass in std and no_std modes, metadata limits pass, and tools/gate.sh ended GATE GREEN including rustdoc and the microcontroller build. Guide links remain explicitly planned for the following documentation rows.
