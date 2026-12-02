// Package knotscgo exposes Rust knot invariants through the optional C library.
// It requires cgo, a C compiler, and target/release/libricemath_knots_capi.a,
// built with cargo build --release -p ricemath-knots-capi before Go builds.
// It accepts the pure Go package's PdCode and BraidWord types and returns its
// LaurentPoly, Poly2, integer, boolean and error types. The pure Go package knots
// is the default: it needs no C compiler or Rust library and supports cross builds.
//
// The C ABI covers 20 invariant functions. AllAStateCircles, AllBStateCircles,
// IsPlusAdequate, IsMinusAdequate, ArfInvariant, BraidIndexLowerBound, BurauMatrix,
// FoxColoringCountMod, IsFoxColorable, KinkCount and RemoveKinks remain available
// only in the pure Go package. Constructors and type methods also remain there.
// Without cgo this package contains documentation only.
package knotscgo
