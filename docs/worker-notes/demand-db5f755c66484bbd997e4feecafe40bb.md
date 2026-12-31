I inspected PLAN.md, Cargo.toml, src/error.rs, and src/lib.rs; PLAN describes an older exact-integer API.
The shared number crate source directory is present, so I will verify its API and workspace patch state.
Then I will adapt the requested module to Error::InvalidInput and Error::NoValue, expose the types, and test.
