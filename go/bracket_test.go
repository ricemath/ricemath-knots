package knots

import "testing"

// Given bracket oracle rows, when state sums run, then exact coefficients and errors agree.
func TestKauffmanBracketJonesPolynomialReplay(t *testing.T) {
	for name, f := range map[string]any{"kauffman_bracket": KauffmanBracket, "jones_polynomial": JonesPolynomial} {
		r := replayExact(t, name, f)
		require(t, r.Rows == 71 && r.ErrorRows == 8, r)
	}
}

// Given adequacy oracle rows, when extreme states run, then both independent routes agree.
func TestAllAStateCirclesAllBStateCirclesIsPlusAdequateIsMinusAdequateReplay(t *testing.T) {
	rows := replayTable(t, "../tests/data/adequacy.tsv", func(r []string) ([]string, error) {
		p, e := rowPD(t, r[2])
		if e != nil {
			return nil, e
		}
		switch r[0] {
		case "all_a_state_circles":
			return vectors(AllAStateCircles(&p)), nil
		case "all_b_state_circles":
			return vectors(AllBStateCircles(&p)), nil
		case "is_plus_adequate":
			return flag(IsPlusAdequate(&p)), nil
		default:
			return flag(IsMinusAdequate(&p)), nil
		}
	})
	require(t, rows == 68, rows)
}

// Given a Markov stabilization, when Jones runs, then either stabilization sign preserves it.
func TestJonesPolynomialMarkovStabilization(t *testing.T) {
	for _, tc := range []struct {
		n int8
		w []int8
	}{{2, []int8{1}}, {2, []int8{1, 1, 1}}, {3, []int8{1, -2, 1, -2}}, {3, []int8{1, 1, 2, 2}}} {
		p := testClosure(t, int(tc.n), tc.w)
		want, e := JonesPolynomial(&p)
		require(t, e == nil, e)
		for _, sign := range []int8{-1, 1} {
			p = testClosure(t, int(tc.n)+1, append(tc.w, sign*tc.n))
			got, e := JonesPolynomial(&p)
			require(t, e == nil && got == want, e)
		}
	}
}

// Given the unknot or an excessive crossing count, when state sums run, then normalization or pd errors result.
func TestKauffmanBracketCrossingLimit(t *testing.T) {
	w := make([]int8, 25)
	for i := range w {
		w[i] = 1
	}
	large := testClosure(t, 2, w)
	empty := PdCodeUnknot()
	for _, f := range []func(*PdCode) (LaurentPoly, error){KauffmanBracket, JonesPolynomial} {
		p, e := f(&empty)
		require(t, e == nil && p == LaurentPolyOne(), e)
		_, e = f(&large)
		require(t, errorOK("InvalidInput:pd", e), e)
	}
}
