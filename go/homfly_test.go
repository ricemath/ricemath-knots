package knots

import (
	"errors"
	"strings"
	"testing"
)

func encodeHomfly(p Poly2) []string {
	vl, vh, ok := p.VRange()
	if !ok {
		return nil
	}
	zl, zh, _ := p.ZRange()
	out := vectors(vl, " ", zl, " ", vh-vl+1, " ", zh-zl+1)
	for v := vl; v <= vh; v++ {
		for z := zl; z <= zh; z++ {
			out = append(out, vectors(p.Coefficient(v, z))...)
		}
	}
	return out
}

// Given generated polynomials and bounds, when replayed, then exact values and named errors agree.
func TestHomflyPolynomialBraidIndexLowerBoundReplay(t *testing.T) {
	replayPort(t, "../tests/fixtures/exact.tsv", func([]string) map[string]any {
		return map[string]any{"homfly_polynomial": func(p *PdCode) ([]string, error) {
			v, e := HomflyPolynomial(p)
			return encodeHomfly(v), e
		}}
	}, 72)
	replayPort(t, "../tests/data/braid_index.tsv", func([]string) map[string]any {
		return map[string]any{"braid_index_lower_bound": BraidIndexLowerBound}
	}, 65)
}

// Given the unknot and every accepted one-crossing code, when evaluated, then P=1.
func TestHomflyPolynomialUnknotAndKinksAreOne(t *testing.T) {
	p := PdCodeUnknot()
	v, e := HomflyPolynomial(&p)
	require(t, e == nil && v == Poly2One(), e)
	found := 0
	for bits := 0; bits < 16; bits++ {
		var crossing [4]uint8
		for j := range crossing {
			crossing[j] = uint8(1 + (bits>>j)&1)
		}
		if p, e := NewPdCode([][4]uint8{crossing}); e == nil {
			v, e := HomflyPolynomial(&p)
			require(t, e == nil && v == Poly2One(), e)
			found++
		}
	}
	require(t, found >= 4, found)
}

// Given opposite trefoil words, when evaluated, then the defining closed form agrees.
func TestHomflyPolynomialTrefoilAndItsMirror(t *testing.T) {
	for _, sign := range []int8{1, -1} {
		p := coloringClosure(t, 2, []int8{sign, sign, sign})
		got, e := HomflyPolynomial(&p)
		want := Poly2Zero()
		for _, term := range [][3]int32{{2, 0, 2}, {4, 0, -1}, {2, 2, 1}} {
			require(t, want.AddTerm(int64(term[2]), int32(sign)*term[0], term[1]) == nil, term)
		}
		require(t, e == nil && got == want, e)
	}
}

// Given 21 crossings, when either HOMFLY API runs, then errors.As identifies InvalidInputError naming pd.
func TestHomflyPolynomialBraidIndexLowerBoundTwentyOneCrossingsAreRejected(t *testing.T) {
	word := make([]int8, 21)
	for i := range word {
		word[i] = 1
	}
	p := coloringClosure(t, 2, word)
	_, e := HomflyPolynomial(&p)
	_, boundErr := BraidIndexLowerBound(&p)
	for _, err := range []error{e, boundErr} {
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "pd" && strings.Contains(invalid.Reason, "MAX_HOMFLY_CROSSINGS"), err)
	}
}

// Given fourteen split kinks, when P needs z^-13, then both APIs return NoValueError.
func TestHomflyPolynomialBraidIndexLowerBoundExponentWindowError(t *testing.T) {
	crossings := make([][4]uint8, 14)
	for i := range crossings {
		a, b := uint8(2*i+1), uint8(2*i+2)
		crossings[i] = [4]uint8{a, a, b, b}
	}
	p, err := NewPdCode(crossings)
	require(t, err == nil, err)
	_, polynomialErr := HomflyPolynomial(&p)
	_, boundErr := BraidIndexLowerBound(&p)
	for _, err := range []error{polynomialErr, boundErr} {
		var noValue *NoValueError
		require(t, errors.As(err, &noValue) && errors.Is(err, ErrNoValue), err)
	}
}
