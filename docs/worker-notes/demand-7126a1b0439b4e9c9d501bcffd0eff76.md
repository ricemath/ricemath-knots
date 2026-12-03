# Worker notes: wasm part 3 (gate step, types check, fixture replay)

- Plan: native example `wasm/examples/fixture_results.rs` prints `R` lines for all 7 fixture files (same column layout) via `call`; `wasm/tests/replay.mjs` replays them on the module through the raw ABI exports and compares bits; `wasm/tests/check-types.mjs` checks knots.js/knots.d.ts/package.json; gate step added; docs section added.
- Read lib.rs and knots.js; all fixture files share the columns function/case/pd/braid/ints/error/o/x.
