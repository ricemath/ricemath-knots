//go:build cgo

package knotscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_knots_capi.a -ldl -lpthread -lm
#include "ricemath_knots.h"

typedef int32_t (*unary_fn)(const void *, void *, rm_knots_error_detail *);
#define UNARY(name) static int32_t call_##name(const void *in, void *out, rm_knots_error_detail *d) { return rm_knots_##name(in, out, d); }
UNARY(component_count)
UNARY(writhe)
UNARY(seifert_circle_count)
UNARY(is_alternating)
UNARY(is_tricolorable)
UNARY(knot_determinant)
UNARY(alexander_polynomial)
UNARY(conway_polynomial)
UNARY(kauffman_bracket)
UNARY(jones_polynomial)
UNARY(mirror)
UNARY(homfly_polynomial)
UNARY(braid_closure)
UNARY(exponent_sum)
UNARY(handle_reduce)
UNARY(is_trivial_braid)
static int32_t call_unary(unary_fn fn, const void *in, void *out, rm_knots_error_detail *d) { return fn(in, out, d); }
*/
import "C"

import (
	"fmt"
	"math/big"
	"unsafe"

	knots "github.com/ricemath/ricemath-knots-rust/go"
)

func pdInput(pd *knots.PdCode) *C.rm_knots_pd {
	if pd == nil {
		return nil
	}
	out := &C.rm_knots_pd{count: C.uint32_t(pd.CrossingCount())}
	for i, c := range pd.Crossings() {
		for j, e := range c {
			out.crossings[i][j] = C.uint8_t(e)
		}
	}
	return out
}

func braidInput(b *knots.BraidWord) *C.rm_knots_braid {
	if b == nil {
		return nil
	}
	out := &C.rm_knots_braid{strands: C.uint32_t(b.Strands()), len: C.uint32_t(b.Len())}
	for i, l := range b.Letters() {
		out.letters[i] = C.int8_t(l)
	}
	return out
}

func statusError(code C.int32_t, d *C.rm_knots_error_detail, names ...string) error {
	if code == 0 {
		return nil
	}
	reason := C.GoString(&d.reason[0])
	if code&255 == C.RM_KNOTS_INVALID_INPUT || code&255 == C.RM_KNOTS_NULL_POINTER {
		name := C.GoString(&d.field[0])
		position := int(code)/256 - 1
		if name == "" && position >= 0 && position < len(names) {
			name = names[position]
		}
		return &knots.InvalidInputError{Name: name, Reason: reason}
	}
	if code&255 == C.RM_KNOTS_NO_VALUE {
		return &knots.NoValueError{Reason: reason}
	}
	return fmt.Errorf("c library status %d: %s", int32(code), reason)
}

// unary keeps C inputs, output and error detail local to one call. Adapters use
// the exact C signature; output types are selected by the conversion function.
func unary[I, O, G any](in *I, fn unsafe.Pointer, convert func(O) (G, error), name string) (G, error) {
	var out O
	var d C.rm_knots_error_detail
	code := C.call_unary(C.unary_fn(fn), unsafe.Pointer(in), unsafe.Pointer(&out), &d)
	return converted(out, statusError(code, &d, name), convert)
}

func invoke[I, O any](in *I, call func(*I, *O, *C.rm_knots_error_detail) C.int32_t, names ...string) (O, error) {
	var out O
	var d C.rm_knots_error_detail
	code := call(in, &out, &d)
	return out, statusError(code, &d, names...)
}

func converted[C, G any](value C, err error, convert func(C) (G, error)) (G, error) {
	if err != nil {
		var zero G
		return zero, err
	}
	return convert(value)
}
func size(v C.size_t) (int, error)          { return int(v), nil }
func integer(v C.int32_t) (int32, error)    { return int32(v), nil }
func boolean(v C.int32_t) (bool, error)     { return v != 0, nil }
func unsigned(v C.uint64_t) (uint64, error) { return uint64(v), nil }

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func laurent(p C.rm_knots_laurent) (knots.LaurentPoly, error) {
	coeffs := make([]int64, int(p.len))
	for i := range coeffs {
		coeffs[i] = int64(p.coeffs[i])
	}
	return knots.LaurentPolyFromCoefficients(int32(p.low), coeffs)
}

func diagramOutput(p C.rm_knots_pd) (knots.PdCode, error) {
	// Preserve the C orientation: output codes need not infer it from bare labels.
	roles := make([]knots.Roles, int(p.count))
	for i := range roles {
		c := p.crossings[i]
		r := knots.Roles{UnderIn: uint8(c[0]), UnderOut: uint8(c[2]), OverIn: uint8(c[1]), OverOut: uint8(c[3]), Positive: p.signs[i] > 0}
		if r.Positive {
			r.OverIn, r.OverOut = r.OverOut, r.OverIn
		}
		roles[i] = r
	}
	// Canonical C labels already start each component at its smallest edge.
	return knots.PdCodeFromOriented(roles)
}

func braidOutput(b C.rm_knots_braid) (knots.BraidWord, error) {
	letters := make([]int8, int(b.len))
	for i := range letters {
		letters[i] = int8(b.letters[i])
	}
	return knots.NewBraidWord(int(b.strands), letters)
}

// ComponentCount returns the Rust component_count result using the pure Go API types.
func ComponentCount(pd *knots.PdCode) int {
	return must(unary(pdInput(pd), C.call_component_count, size, "pd"))
}

// Writhe returns the Rust writhe result using the pure Go API types.
func Writhe(pd *knots.PdCode) int32 { return must(unary(pdInput(pd), C.call_writhe, integer, "pd")) }

// SeifertCircleCount returns the Rust seifert_circle_count result using the pure Go API types.
func SeifertCircleCount(pd *knots.PdCode) int {
	return must(unary(pdInput(pd), C.call_seifert_circle_count, size, "pd"))
}

// IsAlternating returns the Rust is_alternating result using the pure Go API types.
func IsAlternating(pd *knots.PdCode) bool {
	return must(unary(pdInput(pd), C.call_is_alternating, boolean, "pd"))
}

// IsTricolorable returns the Rust is_tricolorable result using the pure Go API types.
func IsTricolorable(pd *knots.PdCode) bool {
	return must(unary(pdInput(pd), C.call_is_tricolorable, boolean, "pd"))
}

// KnotDeterminant returns the Rust knot_determinant result using the pure Go API types.
func KnotDeterminant(pd *knots.PdCode) (uint64, error) {
	return unary(pdInput(pd), C.call_knot_determinant, unsigned, "pd")
}

// AlexanderPolynomial returns the Rust alexander_polynomial result using the pure Go API types.
func AlexanderPolynomial(pd *knots.PdCode) (knots.LaurentPoly, error) {
	return unary(pdInput(pd), C.call_alexander_polynomial, laurent, "pd")
}

// ConwayPolynomial returns the Rust conway_polynomial result using the pure Go API types.
func ConwayPolynomial(pd *knots.PdCode) (knots.LaurentPoly, error) {
	return unary(pdInput(pd), C.call_conway_polynomial, laurent, "pd")
}

// KauffmanBracket returns the Rust kauffman_bracket result using the pure Go API types.
func KauffmanBracket(pd *knots.PdCode) (knots.LaurentPoly, error) {
	return unary(pdInput(pd), C.call_kauffman_bracket, laurent, "pd")
}

// JonesPolynomial returns the Rust jones_polynomial result using the pure Go API types.
func JonesPolynomial(pd *knots.PdCode) (knots.LaurentPoly, error) {
	return unary(pdInput(pd), C.call_jones_polynomial, laurent, "pd")
}

// Mirror returns the Rust mirror result using the pure Go API types.
func Mirror(pd *knots.PdCode) knots.PdCode {
	return must(unary(pdInput(pd), C.call_mirror, diagramOutput, "pd"))
}

// LinkingNumber returns the Rust linking number, with errors naming pd, i or j.
func LinkingNumber(pd *knots.PdCode, i, j int) (int32, error) {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_linking_number(in, C.size_t(i), C.size_t(j), out, d)
	}, "pd", "i", "j")
	return int32(out), err
}

// FoxColoringCount returns the Rust exact 128-bit count as a pure Go big.Int.
func FoxColoringCount(pd *knots.PdCode, p uint32) (*big.Int, error) {
	var lo, hi C.uint64_t
	var detail C.rm_knots_error_detail
	code := C.rm_knots_fox_coloring_count(pdInput(pd), C.uint32_t(p), &lo, &hi, &detail)
	if err := statusError(code, &detail, "pd", "p"); err != nil {
		return nil, err
	}
	count := new(big.Int).Lsh(new(big.Int).SetUint64(uint64(hi)), 64)
	return count.Add(count, new(big.Int).SetUint64(uint64(lo))), nil
}

// HomflyPolynomial returns the Rust two-variable polynomial in the pure Go window.
func HomflyPolynomial(pd *knots.PdCode) (knots.Poly2, error) {
	return unary(pdInput(pd), C.call_homfly_polynomial, poly2, "pd")
}

func poly2(out C.rm_knots_poly2) (knots.Poly2, error) {
	p := knots.Poly2Zero()
	for a, row := range out.coeffs {
		for b, c := range row {
			if err := p.AddTerm(int64(c), int32(a)+knots.Poly2VMin, int32(b)+knots.Poly2ZMin); err != nil {
				return knots.Poly2{}, err
			}
		}
	}
	return p, nil
}

// BraidClosure returns the Rust braid_closure result for the given braid.
func BraidClosure(b *knots.BraidWord) (knots.PdCode, error) {
	return unary(braidInput(b), C.call_braid_closure, diagramOutput, "b")
}

// ExponentSum returns the Rust exponent_sum result for the given braid.
func ExponentSum(b *knots.BraidWord) int32 {
	return must(unary(braidInput(b), C.call_exponent_sum, integer, "b"))
}

// HandleReduce returns the Rust handle_reduce result for the given braid.
func HandleReduce(b *knots.BraidWord) (knots.BraidWord, error) {
	return unary(braidInput(b), C.call_handle_reduce, braidOutput, "b")
}

// IsTrivialBraid returns the Rust is_trivial_braid result for the given braid.
func IsTrivialBraid(b *knots.BraidWord) (bool, error) {
	return unary(braidInput(b), C.call_is_trivial_braid, boolean, "b")
}

// BraidsEqual returns the Rust braids_equal result for two braids.
func BraidsEqual(a, b *knots.BraidWord) (bool, error) {
	out, err := invoke(braidInput(a), func(in *C.rm_knots_braid, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_braids_equal(in, braidInput(b), out, d)
	}, "a", "b")
	return out != 0, err
}

// SigmaCompare returns the Rust sigma_compare result for two braids.
func SigmaCompare(a, b *knots.BraidWord) (int, error) {
	out, err := invoke(braidInput(a), func(in *C.rm_knots_braid, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_sigma_compare(in, braidInput(b), out, d)
	}, "a", "b")
	return int(out), err
}
