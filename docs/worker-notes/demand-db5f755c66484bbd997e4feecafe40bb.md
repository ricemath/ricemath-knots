I inspected PLAN.md, Cargo.toml, src/error.rs, and src/lib.rs; PLAN describes an older exact-integer API.
The shared number crate source directory is present, so I will verify its API and workspace patch state.
Then I will adapt the requested module to Error::InvalidInput and Error::NoValue, expose the types, and test.
The number module and exports are written. Notice generation initially failed because lockfiles did not yet include the dependency; next I am updating them offline and will rerun notices and Rust checks.
Offline root and Python lock resolution succeeded; number unit tests pass (4/4). The first fmt check found only a formatting difference, so I am applying rustfmt and checking library clippy plus notice/lint consistency now.
- 2026-12-31T11:57:51Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/number-types.md, Cargo.lock, Cargo.toml, NOTICE, docs/worker-notes/demand-db5f755c66484bbd997e4feecafe40bb.md, go/NOTICE, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, src/lib.rs, src/number.rs, tools/lint/baseline.d/number-types.txt.
