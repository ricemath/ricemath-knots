package knots

import (
	"errors"
	"strings"
	"testing"
)

func homflyClosure(t *testing.T, n int, word ...int8) PdCode {
	t.Helper()
	b, e := NewBraidWord(n, word)
	require(t, e == nil, e)
	p, e := BraidClosure(&b)
	require(t, e == nil, e)
	return p
}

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
	for a := uint8(1); a <= 2; a++ {
		for b := uint8(1); b <= 2; b++ {
			for c := uint8(1); c <= 2; c++ {
				for d := uint8(1); d <= 2; d++ {
					p, e := NewPdCode([][4]uint8{{a, b, c, d}})
					if e == nil {
						v, e := HomflyPolynomial(&p)
						require(t, e == nil && v == Poly2One(), e)
						found++
					}
				}
			}
		}
	}
	require(t, found >= 4, found)
}

// Given opposite trefoil words, when evaluated, then the defining closed form agrees.
func TestHomflyPolynomialTrefoilAndItsMirror(t *testing.T) {
	for _, sign := range []int8{1, -1} {
		p := homflyClosure(t, 2, sign, sign, sign)
		got, e := HomflyPolynomial(&p)
		want := Poly2Zero()
		for _, term := range [][3]int32{{2, 0, 2}, {4, 0, -1}, {2, 2, 1}} {
			require(t, want.AddTerm(int64(term[2]), int32(sign)*term[0], term[1]) == nil, term)
		}
		require(t, e == nil && got == want, e)
	}
}

func homflyCases(t *testing.T) []PdCode {
	return []PdCode{homflyClosure(t, 2, 1, 1), homflyClosure(t, 2, 1, 1, 1), homflyClosure(t, 2, -1, -1, -1), homflyClosure(t, 3, 1, -2, 1, -2)}
}

func homflyMonomial(t *testing.T, p Poly2, factor int64, dv, dz int32) Poly2 {
	t.Helper()
	out := Poly2Zero()
	for v := Poly2VMin; v <= Poly2VMax; v++ {
		for z := Poly2ZMin; z <= Poly2ZMax; z++ {
			require(t, out.AddTerm(p.Coefficient(v, z)*factor, v+dv, z+dz) == nil, "shift")
		}
	}
	return out
}

// Given every crossing of four closures, when switched and smoothed, then the skein relation holds.
func TestHomflyPolynomialSkeinAtEveryCrossing(t *testing.T) {
	for _, p := range homflyCases(t) {
		for x := 0; x < p.CrossingCount(); x++ {
			switched, e := p.Switched(x)
			require(t, e == nil, e)
			plus, minus := p, switched
			if sign, _ := p.Sign(x); sign < 0 {
				plus, minus = minus, plus
			}
			smooth, extra, e := p.Smoothed(x)
			require(t, e == nil, e)
			pp, e := HomflyPolynomial(&plus)
			require(t, e == nil, e)
			pm, e := HomflyPolynomial(&minus)
			require(t, e == nil, e)
			ps, e := HomflyPolynomial(&smooth)
			require(t, e == nil, e)
			for i := 0; i < extra; i++ {
				ps, e = homflyMonomial(t, ps, 1, -1, -1).CheckedAdd(homflyMonomial(t, ps, -1, 1, -1))
				require(t, e == nil, e)
			}
			sum, e := homflyMonomial(t, pp, 1, -1, 0).CheckedAdd(homflyMonomial(t, pm, -1, 1, 0))
			require(t, e == nil, e)
			sum, e = sum.CheckedAdd(homflyMonomial(t, ps, -1, 0, 1))
			require(t, e == nil && sum.IsZero(), x)
		}
	}
}

// Given four closures, when mirrored, then P becomes P(-v^-1,z).
func TestHomflyPolynomialMirrorImageSubstitutesVariable(t *testing.T) {
	for _, p := range homflyCases(t) {
		original, e := HomflyPolynomial(&p)
		require(t, e == nil, e)
		image := Mirror(&p)
		got, e := HomflyPolynomial(&image)
		require(t, e == nil, e)
		want := Poly2Zero()
		for v := Poly2VMin; v <= Poly2VMax; v++ {
			for z := Poly2ZMin; z <= Poly2ZMax; z++ {
				sign := int64(1)
				if v&1 != 0 {
					sign = -1
				}
				require(t, want.AddTerm(original.Coefficient(v, z)*sign, -v, z) == nil, "mirror")
			}
		}
		require(t, got == want, "mirror polynomial")
	}
}

// Given 21 crossings, when either HOMFLY API runs, then errors.As identifies InvalidInputError naming pd.
func TestHomflyPolynomialBraidIndexLowerBoundTwentyOneCrossingsAreRejected(t *testing.T) {
	word := make([]int8, 21)
	for i := range word {
		word[i] = 1
	}
	p := homflyClosure(t, 2, word...)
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
