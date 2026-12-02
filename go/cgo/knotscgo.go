//go:build cgo

package knotscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_knots_capi.a -ldl -lpthread -lm
#include "ricemath_k.h"

typedef int32_t (*unary_fn)(const void *, void *, rm_knots_error_detail *);
#define UNARY(id, name) static int32_t call_##id(const void *in, void *out, rm_knots_error_detail *d) { return rm_knots_##name(in, out, d); } static unary_fn id(void) { return call_##id; }
UNARY(cc, component_count)
UNARY(wr, writhe)
UNARY(sc, seifert_circle_count)
UNARY(al, is_alternating)
UNARY(tc, is_tricolorable)
UNARY(dt, knot_determinant)
UNARY(ap, alexander_polynomial)
UNARY(cp, conway_polynomial)
UNARY(kb, kauffman_bracket)
UNARY(jp, jones_polynomial)
UNARY(mi, mirror)
UNARY(hp, homfly_polynomial)
UNARY(bc, braid_closure)
UNARY(es, exponent_sum)
UNARY(hr, handle_reduce)
UNARY(tb, is_trivial_braid)
static int32_t call_unary(unary_fn fn, const void *in, void *out, rm_knots_error_detail *d) { return fn(in, out, d); }
*/
import "C"

import (
	"fmt"
	"math/big"
	"unsafe"

	k "github.com/ricemath/ricemath-knots-rust/go"
)

func pd(d *k.PdCode) *C.rm_knots_pd {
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

func braid(b *k.BraidWord) *C.rm_knots_braid {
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
		return &k.InvalidInputError{Name: name, Reason: reason}
	}
	if code&255 == C.RM_KNOTS_NO_VALUE {
		return &k.NoValueError{Reason: reason}
	}
	return fmt.Errorf("c library status %d: %s", int32(code), reason)
}

// call keeps C inputs, output and error detail local to one call. Adapters use
// the exact C signature; output types are selected by the conversion function.
func call[I, O, G any](in *I, fn C.unary_fn, convert func(O) (G, error), name string) (G, error) {
	var out O
	var d C.rm_knots_error_detail
	src, dst := unsafe.Pointer(in), unsafe.Pointer(&out)
	code := C.call_unary(fn, src, dst, &d)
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

func poly(p C.rm_knots_laurent) (k.LaurentPoly, error) {
	coeffs := make([]int64, int(p.len))
	for i := range coeffs {
		coeffs[i] = int64(p.coeffs[i])
	}
	return k.LaurentPolyFromCoefficients(int32(p.low), coeffs)
}

func diagram(p C.rm_knots_pd) (k.PdCode, error) {
	// Preserve the C orientation: output codes need not infer it from bare labels.
	roles := make([]k.Roles, int(p.count))
	for i := range roles {
		c := p.crossings[i]
		r := k.Roles{UnderIn: uint8(c[0]), UnderOut: uint8(c[2]), OverIn: uint8(c[1]), OverOut: uint8(c[3]), Positive: p.signs[i] > 0}
		if r.Positive {
			r.OverIn, r.OverOut = r.OverOut, r.OverIn
		}
		roles[i] = r
	}
	// Canonical C labels already start each component at its smallest edge.
	return k.PdCodeFromOriented(roles)
}

func word(b C.rm_knots_braid) (k.BraidWord, error) {
	letters := make([]int8, int(b.len))
	for i := range letters {
		letters[i] = int8(b.letters[i])
	}
	return k.NewBraidWord(int(b.strands), letters)
}

// ComponentCount returns the Rust component_count result using the pure Go API types.
func ComponentCount(d *k.PdCode) int { return must(call(pd(d), C.cc(), size, "pd")) }

// Writhe returns the Rust writhe result using the pure Go API types.
func Writhe(d *k.PdCode) int32 { return must(call(pd(d), C.wr(), integer, "pd")) }

// SeifertCircleCount returns the Rust seifert_circle_count result using the pure Go API types.
func SeifertCircleCount(d *k.PdCode) int { return must(call(pd(d), C.sc(), size, "pd")) }

// IsAlternating returns the Rust is_alternating result using the pure Go API types.
func IsAlternating(d *k.PdCode) bool { return must(call(pd(d), C.al(), boolean, "pd")) }

// IsTricolorable returns the Rust is_tricolorable result using the pure Go API types.
func IsTricolorable(d *k.PdCode) bool { return must(call(pd(d), C.tc(), boolean, "pd")) }

// KnotDeterminant returns the Rust knot_determinant result using the pure Go API types.
func KnotDeterminant(d *k.PdCode) (uint64, error) { return call(pd(d), C.dt(), unsigned, "pd") }

// AlexanderPolynomial returns the Rust alexander_polynomial result using the pure Go API types.
func AlexanderPolynomial(d *k.PdCode) (k.LaurentPoly, error) { return call(pd(d), C.ap(), poly, "pd") }

// ConwayPolynomial returns the Rust conway_polynomial result using the pure Go API types.
func ConwayPolynomial(d *k.PdCode) (k.LaurentPoly, error) { return call(pd(d), C.cp(), poly, "pd") }

// KauffmanBracket returns the Rust kauffman_bracket result using the pure Go API types.
func KauffmanBracket(d *k.PdCode) (k.LaurentPoly, error) { return call(pd(d), C.kb(), poly, "pd") }

// JonesPolynomial returns the Rust jones_polynomial result using the pure Go API types.
func JonesPolynomial(d *k.PdCode) (k.LaurentPoly, error) { return call(pd(d), C.jp(), poly, "pd") }

// Mirror returns the Rust mirror result using the pure Go API types.
func Mirror(d *k.PdCode) k.PdCode { return must(call(pd(d), C.mi(), diagram, "pd")) }

// LinkingNumber returns the Rust linking number, with errors naming pd, i or j.
func LinkingNumber(pd *k.PdCode, i, j int) (int32, error) {
	out, err := invoke(pd(d), func(in *C.rm_knots_pd, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_linking_number(in, C.size_t(i), C.size_t(j), out, d)
	}, "pd", "i", "j")
	return int32(out), err
}

// FoxColoringCount returns the Rust exact 128-bit count as a pure Go big.Int.
func FoxColoringCount(pd *k.PdCode, p uint32) (*big.Int, error) {
	var lo, hi C.uint64_t
	var detail C.rm_knots_error_detail
	code := C.rm_knots_fox_coloring_count(pd(d), C.uint32_t(p), &lo, &hi, &detail)
	if err := statusError(code, &detail, "pd", "p"); err != nil {
		return nil, err
	}
	count := new(big.Int).Lsh(new(big.Int).SetUint64(uint64(hi)), 64)
	return count.Add(count, new(big.Int).SetUint64(uint64(lo))), nil
}

// HomflyPolynomial returns the Rust two-variable polynomial in the pure Go window.
func HomflyPolynomial(d *k.PdCode) (k.Poly2, error) { return call(pd(d), C.hp(), poly2, "pd") }

func poly2(out C.rm_knots_laurent2) (k.Poly2, error) {
	p := k.Poly2Zero()
	for a, row := range out.coeffs {
		for b, c := range row {
			if err := p.AddTerm(int64(c), int32(a)+k.Poly2VMin, int32(b)+k.Poly2ZMin); err != nil {
				return k.Poly2{}, err
			}
		}
	}
	return p, nil
}

// BraidClosure returns the Rust braid_closure result for the given braid.
func BraidClosure(b *k.BraidWord) (k.PdCode, error) { return call(braid(b), C.bc(), diagram, "b") }

// ExponentSum returns the Rust exponent_sum result for the given braid.
func ExponentSum(b *k.BraidWord) int32 { return must(call(braid(b), C.es(), integer, "b")) }

// HandleReduce returns the Rust handle_reduce result for the given braid.
func HandleReduce(b *k.BraidWord) (k.BraidWord, error) { return call(braid(b), C.hr(), word, "b") }

// IsTrivialBraid returns the Rust is_trivial_braid result for the given braid.
func IsTrivialBraid(b *k.BraidWord) (bool, error) { return call(braid(b), C.tb(), boolean, "b") }

// BraidsEqual returns the Rust braids_equal result for two braids.
func BraidsEqual(a, b *k.BraidWord) (bool, error) {
	out, err := invoke(braid(a), func(in *C.rm_knots_braid, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_braids_equal(in, braid(b), out, d)
	}, "a", "b")
	return out != 0, err
}

// SigmaCompare returns the Rust sigma_compare result for two braids.
func SigmaCompare(a, b *k.BraidWord) (int, error) {
	out, err := invoke(braid(a), func(in *C.rm_knots_braid, out *C.int32_t, d *C.rm_knots_error_detail) C.int32_t {
		return C.rm_knots_sigma_compare(in, braid(b), out, d)
	}, "a", "b")
	return int(out), err
}
