// Package knotscgo calls Rust through the C library using knots.PdCode, BraidWord, LaurentPoly, Poly2 and error types.
// It needs cgo, a C compiler and target/release/libricemath_knots_capi.a (cargo build --release -p ricemath-knots-capi).
// This package is for tests in a clone of the repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does). Then run
// go test -tags ricemath_capi ./cgo/... in the go folder. It does not work from the module cache.
// Pure Go knots is the default; its constructors, methods, AllAStateCircles, AllBStateCircles, IsPlusAdequate,
// IsMinusAdequate, ArfInvariant, BraidIndexLowerBound, BurauMatrix, FoxColoringCountMod, IsFoxColorable, KinkCount and RemoveKinks remain pure Go only. Without cgo only documentation builds.
package knotscgo
