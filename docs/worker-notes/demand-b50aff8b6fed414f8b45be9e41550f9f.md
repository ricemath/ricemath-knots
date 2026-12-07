# Worker notes: KNOTS-SVERIF-FIX-R2-2-PROPERTY-STATEMENTS-D4
Plan: add property tests over fresh_words in tests/sverif.rs for D4.1, D4.4-6, D4.9, D4.10, D4.13, D4.15-17
(Jones mirror, Jones(1), sigma_compare antisymmetry, Burau at t=1, PD relabel invariance, others per dod.md),
then mark each statement yes/no in docs/sverif/report.md. No code fixes. Run cargo test + tools/gate.sh.
- tests added for D4.1/4/5/6/9/10/13/15/16/17; split-union /p of dod.md D4.10 is wrong (product holds, crate right); connected sum c*d/p checked; 22 passed. Next: report + gate.
- 2026-12-07T08:55:15Z launcher: no commit for 61 s; 246 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-b50aff8b6fed414f8b45be9e41550f9f.md, tests/sverif.rs.
- 2026-12-07T08:56:17Z launcher: no commit for 61 s; 308 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-b50aff8b6fed414f8b45be9e41550f9f.md, tests/sverif.rs.
- 2026-12-07T08:57:18Z launcher: no commit for 60 s; 369 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-b50aff8b6fed414f8b45be9e41550f9f.md, tests/sverif.rs.
- 2026-12-07T08:58:18Z launcher: no commit for 60 s; 429 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-b50aff8b6fed414f8b45be9e41550f9f.md, tests/sverif.rs.
- 2026-12-07T08:59:21Z launcher: no commit for 62 s; 493 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-b50aff8b6fed414f8b45be9e41550f9f.md, tests/sverif.rs.
- 2026-12-07T09:00:26Z launcher: no commit for 61 s; 557 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-b50aff8b6fed414f8b45be9e41550f9f.md, tests/sverif.rs.
- 2026-12-07T09:01:27Z launcher: no commit for 60 s; 618 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-b50aff8b6fed414f8b45be9e41550f9f.md, tests/sverif.rs.
- 2026-12-07T09:02:30Z launcher: no commit for 61 s; 682 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-b50aff8b6fed414f8b45be9e41550f9f.md, tests/sverif.rs.
- 2026-12-07T09:03:31Z launcher: no commit for 60 s; 743 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-b50aff8b6fed414f8b45be9e41550f9f.md, tests/sverif.rs.
- gate: clippy large_stack_arrays fixed (vec!); gate rerun in progress (long, >10 min).
- gate: tools/gate.sh exit 0, last line GATE GREEN. Done.
