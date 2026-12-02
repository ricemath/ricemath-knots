//go:build cgo

package knotscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_knots_capi.a -ldl -lpthread -lm
#include "ricemath_knots.h"

typedef int32_t (*call_fn)(const void *, const void *, size_t, size_t, void *, rm_knots_error_detail *);
#define CALL(id, name) static int32_t call_##id(const void *a, const void *b, size_t i, size_t j, void *out, rm_knots_error_detail *d) { return rm_knots_##name(a, out, d); } static call_fn id(void) { return call_##id; }
CALL(cc, component_count)
CALL(wr, writhe)
CALL(sc, seifert_circle_count)
CALL(al, is_alternating)
CALL(tc, is_tricolorable)
CALL(dt, knot_determinant)
CALL(ap, alexander_polynomial)
CALL(cp, conway_polynomial)
CALL(kb, kauffman_bracket)
CALL(jp, jones_polynomial)
CALL(mi, mirror)
CALL(hp, homfly_polynomial)
CALL(bc, braid_closure)
CALL(es, exponent_sum)
CALL(hr, handle_reduce)
CALL(tb, is_trivial_braid)
#define EXTRA(id, expression) static int32_t call_##id(const void *a, const void *b, size_t i, size_t j, void *out, rm_knots_error_detail *d) { return expression; } static call_fn id(void) { return call_##id; }
EXTRA(ln, rm_knots_linking_number(a, i, j, out, d))
EXTRA(fc, rm_knots_fox_coloring_count(a, (uint32_t)i, out, (uint64_t *)out + 1, d))
EXTRA(be, rm_knots_braids_equal(a, b, out, d))
EXTRA(co, rm_knots_sigma_compare(a, b, out, d))
static int32_t invoke(call_fn fn, const void *a, const void *b, size_t i, size_t j, void *out, rm_knots_error_detail *d) { return fn(a, b, i, j, out, d); }
*/
import "C"

import (
	"fmt"
	"math/big"
	"unsafe"

	k "github.com/ricemath/ricemath-knots-rust/go"
)

type input struct {
	a, b  unsafe.Pointer
	i, j  C.size_t
	names []string
}

func pd(d *k.PdCode, indices ...int) input {
	var out *C.rm_knots_pd
	if d != nil {
		out = &C.rm_knots_pd{count: C.uint32_t(d.CrossingCount())}
		for i, c := range d.Crossings() {
			for j, e := range c {
				out.crossings[i][j] = C.uint8_t(e)
			}
		}
	}
	in := input{a: unsafe.Pointer(out), names: []string{"pd", "i", "j"}}
	if len(indices) > 0 {
		in.i = C.size_t(indices[0])
	}
	if len(indices) > 1 {
		in.j = C.size_t(indices[1])
	}
	return in
}

func braid(a *k.BraidWord, second ...*k.BraidWord) input {
	var out *C.rm_knots_braid
	if a != nil {
		out = &C.rm_knots_braid{strands: C.uint32_t(a.Strands()), len: C.uint32_t(a.Len())}
		for i, l := range a.Letters() {
			out.letters[i] = C.int8_t(l)
		}
	}
	in := input{a: unsafe.Pointer(out), names: []string{"b"}}
	if len(second) > 0 {
		in.b, in.names = braid(second[0]).a, []string{"a", "b"}
	}
	return in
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

// call passes only pointer-free C records, with fresh output and detail per call.
func call[O, G any](in input, fn C.call_fn, convert func(O) (G, error)) (G, error) {
	var out O
	var d C.rm_knots_error_detail
	// The typed C adapters and converters select the same output representation.
	dst := unsafe.Pointer(&out)
	code := C.invoke(fn, in.a, in.b, in.i, in.j, dst, &d)
	if err := statusError(code, &d, in.names...); err != nil {
		var zero G
		return zero, err
	}
	return convert(out)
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
func ComponentCount(d *k.PdCode) int { return must(call(pd(d), C.cc(), size)) }

// Writhe returns the Rust writhe result.
func Writhe(d *k.PdCode) int32 { return must(call(pd(d), C.wr(), integer)) }

// SeifertCircleCount returns the Rust seifert_circle_count result using the pure Go API types.
func SeifertCircleCount(d *k.PdCode) int { return must(call(pd(d), C.sc(), size)) }

// IsAlternating returns the Rust is_alternating result using the pure Go API types.
func IsAlternating(d *k.PdCode) bool { return must(call(pd(d), C.al(), boolean)) }

// IsTricolorable returns the Rust is_tricolorable result using the pure Go API types.
func IsTricolorable(d *k.PdCode) bool { return must(call(pd(d), C.tc(), boolean)) }

// KnotDeterminant returns the Rust knot_determinant result using the pure Go API types.
func KnotDeterminant(d *k.PdCode) (uint64, error) { return call(pd(d), C.dt(), unsigned) }

// AlexanderPolynomial returns the Rust alexander_polynomial result using the pure Go API types.
func AlexanderPolynomial(d *k.PdCode) (k.LaurentPoly, error) { return call(pd(d), C.ap(), poly) }

// ConwayPolynomial returns the Rust conway_polynomial result using the pure Go API types.
func ConwayPolynomial(d *k.PdCode) (k.LaurentPoly, error) { return call(pd(d), C.cp(), poly) }

// KauffmanBracket returns the Rust kauffman_bracket result using the pure Go API types.
func KauffmanBracket(d *k.PdCode) (k.LaurentPoly, error) { return call(pd(d), C.kb(), poly) }

// JonesPolynomial returns the Rust jones_polynomial result using the pure Go API types.
func JonesPolynomial(d *k.PdCode) (k.LaurentPoly, error) { return call(pd(d), C.jp(), poly) }

// Mirror returns the Rust mirror result using the pure Go API types.
func Mirror(d *k.PdCode) k.PdCode { return must(call(pd(d), C.mi(), diagram)) }

// LinkingNumber returns the Rust linking number, with errors naming pd, i or j.
func LinkingNumber(d *k.PdCode, i, j int) (int32, error) { return call(pd(d, i, j), C.ln(), integer) }

// FoxColoringCount returns the Rust exact count as a pure Go big.Int.
func FoxColoringCount(d *k.PdCode, p uint32) (*big.Int, error) {
	in := pd(d)
	in.i, in.names = C.size_t(p), []string{"pd", "p"}
	return call(in, C.fc(), count)
}

func count(parts [2]C.uint64_t) (*big.Int, error) {
	n := new(big.Int).Lsh(new(big.Int).SetUint64(uint64(parts[1])), 64)
	return n.Add(n, new(big.Int).SetUint64(uint64(parts[0]))), nil
}

// HomflyPolynomial returns the Rust two-variable polynomial in the pure Go window.
func HomflyPolynomial(d *k.PdCode) (k.Poly2, error) { return call(pd(d), C.hp(), poly2) }

func poly2(out C.rm_knots_poly2) (k.Poly2, error) {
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
func BraidClosure(b *k.BraidWord) (k.PdCode, error) { return call(braid(b), C.bc(), diagram) }

// ExponentSum returns the Rust exponent_sum result for the given braid.
func ExponentSum(b *k.BraidWord) int32 { return must(call(braid(b), C.es(), integer)) }

// HandleReduce returns the Rust handle_reduce result for the given braid.
func HandleReduce(b *k.BraidWord) (k.BraidWord, error) { return call(braid(b), C.hr(), word) }

// IsTrivialBraid returns the Rust is_trivial_braid result for the given braid.
func IsTrivialBraid(b *k.BraidWord) (bool, error) { return call(braid(b), C.tb(), boolean) }

// BraidsEqual returns the Rust braids_equal result for two braids.
func BraidsEqual(a, b *k.BraidWord) (bool, error) { return call(braid(a, b), C.be(), boolean) }

// SigmaCompare returns the Rust Dehornoy order for two braids.
func SigmaCompare(a, b *k.BraidWord) (int, error) { return call(braid(a, b), C.co(), ordering) }
func ordering(v C.int32_t) (int, error)           { return int(v), nil }
