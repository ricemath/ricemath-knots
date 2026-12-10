# Contributing

The Go code is a port. Its behaviour comes from the Rust crate and from spec/ in this repository. A change starts there.

## Test

- In go/, run `go test ./...`.
- For everything, run `tools/gate.sh` from the repository root. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The lint settings are in `.golangci.yml`.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures of the repository. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-knots/issues.
