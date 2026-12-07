# demand-e5c4913ebd0f438fb5c95e48b8fed935
Plan: make wasm/tests/replay.mjs and perl/t read tests/sverif/generated/fresh_points.tsv like capi/tests/replay.rs,
for exported functions; update docs/sverif/report.md D5 rows + close F3. Tests only, no code fixes.
- wrote fresh-point block in wasm/tests/replay.mjs; next build wasm and run
- wasm fresh replay passes 804 rows, fails on changed value; next perl
- perl/t/18-fresh.t written; 19 s; debugging failures
- 2026-12-07T13:02:49Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/18-fresh.t, wasm/tests/replay.mjs.
- moved perl fresh replay into perl/t/17-homfly.t: 00-dist.t needs MANIFEST, out of scope
- report updated; running tools/gate.sh
- 2026-12-07T13:05:51Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:06:52Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:07:54Z launcher: no commit for 60 s; 548 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:08:56Z launcher: no commit for 60 s; 610 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:09:59Z launcher: no commit for 62 s; 674 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:10:59Z launcher: no commit for 60 s; 734 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:12:00Z launcher: no commit for 60 s; 794 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:13:00Z launcher: no commit for 60 s; 855 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:14:01Z launcher: no commit for 60 s; 915 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- gate still running at ~25 min
- 2026-12-07T13:16:01Z launcher: no commit for 60 s; 1036 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:17:02Z launcher: no commit for 60 s; 1096 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:18:02Z launcher: no commit for 60 s; 1156 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:19:02Z launcher: no commit for 60 s; 1217 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:20:03Z launcher: no commit for 60 s; 1278 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- DONE: tools/gate.sh exit 0, GATE GREEN; wasm 804 fresh rows, perl subtest 'fresh points replay' pass
- 2026-12-07T13:22:04Z launcher: no commit for 60 s; 1398 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:23:04Z launcher: no commit for 60 s; 1459 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
- 2026-12-07T13:24:05Z launcher: no commit for 60 s; 1519 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-e5c4913ebd0f438fb5c95e48b8fed935.md, perl/t/17-homfly.t, wasm/tests/replay.mjs.
