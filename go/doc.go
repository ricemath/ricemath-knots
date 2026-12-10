// Package knots calculates knot and braid invariants from diagrams that the
// caller gives. It is a port of the Rust crate ricemath-knots of this
// repository. All results are exact integers or integer polynomials.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Conventions
//
// Polynomial coefficients are integers. The Jones polynomial uses s = t^(1/2).
// The Alexander polynomial uses t. The HOMFLY-PT polynomial uses v and z. No
// physical units are involved. Component and crossing indices start at zero.
// Edge labels start at one.
//
// # Types
//
// The type set is [PdCode], [Roles], [BraidWord], [LaurentPoly] and [Poly2].
// Make a diagram with [NewPdCode], [PdCodeFromOriented] or [PdCodeUnknot].
// Make a braid word with [NewBraidWord].
//
// # Errors
//
// A function that can fail returns a value and an error. Use errors.Is with
// [ErrInvalidInput] or [ErrNoValue] to find the class of an error. Use
// errors.As with [InvalidInputError] or [NoValueError] to read its fields.
//
// # Examples
//
// See the examples of this package in the file example_test.go, for example
// [ExampleAlexanderPolynomial].
package knots
