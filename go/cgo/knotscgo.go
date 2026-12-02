//go:build cgo

package knotscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_knots_capi.a -ldl -lpthread -lm
#include "ricemath_knots.h"
*/
import "C"

import (
	"fmt"
	"math/big"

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
	return fmt.Errorf("C library status %d: %s", int32(code), reason)
}

// invoke owns distinct output and detail records for the duration of one C call.
func invoke[I, O any](in *I, call func(*I, *O, *C.rm_knots_error_detail) C.int32_t, names ...string) (O, error) {
	var out O
	var detail C.rm_knots_error_detail
	code := call(in, &out, &detail)
	return out, statusError(code, &detail, names...)
}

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
	// FromOriented relabels, so restore the C labels by validating the bare code
	// when its orientation is defined. C output uses canonical labels already.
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
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.size_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_component_count(in, out, d)
	}, "pd")
	return int(must(out, err))
}

// Writhe returns the Rust writhe result using the pure Go API types.
func Writhe(pd *knots.PdCode) int32 {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_writhe(in, out, d)
	}, "pd")
	return int32(must(out, err))
}

// SeifertCircleCount returns the Rust seifert_circle_count result using the pure Go API types.
func SeifertCircleCount(pd *knots.PdCode) int {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.size_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_seifert_circle_count(in, out, d)
	}, "pd")
	return int(must(out, err))
}

// IsAlternating returns the Rust is_alternating result using the pure Go API types.
func IsAlternating(pd *knots.PdCode) bool {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_is_alternating(in, out, d)
	}, "pd")
	return must(out, err) != 0
}

// IsTricolorable returns the Rust is_tricolorable result using the pure Go API types.
func IsTricolorable(pd *knots.PdCode) bool {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_is_tricolorable(in, out, d)
	}, "pd")
	return must(out, err) != 0
}

// KnotDeterminant returns the Rust knot_determinant result using the pure Go API types.
func KnotDeterminant(pd *knots.PdCode) (uint64, error) {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.uint64_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_knot_determinant(in, out, d)
	}, "pd")
	return uint64(out), err
}

// AlexanderPolynomial returns the Rust alexander_polynomial result using the pure Go API types.
func AlexanderPolynomial(pd *knots.PdCode) (knots.LaurentPoly, error) {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.rm_knots_laurent, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_alexander_polynomial(in, out, d)
	}, "pd")
	if err != nil {
		return knots.LaurentPoly{}, err
	}
	return laurent(out)
}

// ConwayPolynomial returns the Rust conway_polynomial result using the pure Go API types.
func ConwayPolynomial(pd *knots.PdCode) (knots.LaurentPoly, error) {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.rm_knots_laurent, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_conway_polynomial(in, out, d)
	}, "pd")
	if err != nil {
		return knots.LaurentPoly{}, err
	}
	return laurent(out)
}

// KauffmanBracket returns the Rust kauffman_bracket result using the pure Go API types.
func KauffmanBracket(pd *knots.PdCode) (knots.LaurentPoly, error) {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.rm_knots_laurent, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_kauffman_bracket(in, out, d)
	}, "pd")
	if err != nil {
		return knots.LaurentPoly{}, err
	}
	return laurent(out)
}

// JonesPolynomial returns the Rust jones_polynomial result using the pure Go API types.
func JonesPolynomial(pd *knots.PdCode) (knots.LaurentPoly, error) {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.rm_knots_laurent, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_jones_polynomial(in, out, d)
	}, "pd")
	if err != nil {
		return knots.LaurentPoly{}, err
	}
	return laurent(out)
}

// Mirror returns the Rust mirror result using the pure Go API types.
func Mirror(pd *knots.PdCode) knots.PdCode {
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.rm_knots_pd, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_mirror(in, out, d)
	}, "pd")
	return must(diagramOutput(must(out, err)))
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
	out, err := invoke(pdInput(pd), func(in *C.rm_knots_pd, out *C.rm_knots_poly2, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_homfly_polynomial(in, out, d)
	}, "pd")
	p := knots.Poly2Zero()
	if err != nil {
		return p, err
	}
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
	out, err := invoke(braidInput(b), func(in *C.rm_knots_braid, out *C.rm_knots_pd, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_braid_closure(in, out, d)
	}, "b")
	if err != nil {
		return knots.PdCode{}, err
	}
	return diagramOutput(out)
}

// ExponentSum returns the Rust exponent_sum result for the given braid.
func ExponentSum(b *knots.BraidWord) int32 {
	out, err := invoke(braidInput(b), func(in *C.rm_knots_braid, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_exponent_sum(in, out, d)
	}, "b")
	return int32(must(out, err))
}

// HandleReduce returns the Rust handle_reduce result for the given braid.
func HandleReduce(b *knots.BraidWord) (knots.BraidWord, error) {
	out, err := invoke(braidInput(b), func(in *C.rm_knots_braid, out *C.rm_knots_braid, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_handle_reduce(in, out, d)
	}, "b")
	if err != nil {
		return knots.BraidWord{}, err
	}
	return braidOutput(out)
}

// IsTrivialBraid returns the Rust is_trivial_braid result for the given braid.
func IsTrivialBraid(b *knots.BraidWord) (bool, error) {
	out, err := invoke(braidInput(b), func(in *C.rm_knots_braid, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_is_trivial_braid(in, out, d)
	}, "b")
	return out != 0, err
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
