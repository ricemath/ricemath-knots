// Package knotscgo calls Rust through the optional C library, using knots.PdCode,
// BraidWord, LaurentPoly, Poly2 and error types. It requires cgo, a C compiler and
// target/release/libricemath_knots_capi.a (cargo build --release -p ricemath-knots-capi).
// Pure Go knots is the default. Only its constructors, methods and these functions
// remain exclusive to pure Go: AllAStateCircles, AllBStateCircles, IsPlusAdequate,
// IsMinusAdequate, ArfInvariant, BraidIndexLowerBound, BurauMatrix, FoxColoringCountMod,
// IsFoxColorable, KinkCount and RemoveKinks. Without cgo only this documentation builds.
package knotscgo
