// Package knotscgo calls Rust through the optional C library, using knots.PdCode,
// BraidWord, LaurentPoly, Poly2 and error types. It requires cgo, a C compiler and
// target/release/libricemath_knots_capi.a (cargo build --release -p ricemath-knots-capi).
// Pure Go knots is the default; its constructors, methods, AllAStateCircles, AllBStateCircles, IsPlusAdequate,
// IsMinusAdequate, ArfInvariant, BraidIndexLowerBound, BurauMatrix, FoxColoringCountMod,
// IsFoxColorable, KinkCount and RemoveKinks remain pure Go only. Without cgo only documentation builds.
package knotscgo
