package knots

import "testing"

// Given oracle diagrams, when knot invariants run, then exact values and named errors agree.
func TestReplayAlexanderPolynomial(t *testing.T) {
	for _, tc := range []struct {
		name         string
		rows, errors int
		run          func(*replayRow) ([]string, error)
	}{
		{"alexander_polynomial", 72, 35, func(r *replayRow) ([]string, error) { return replayPD(r, AlexanderPolynomial, laurent) }},
		{"conway_polynomial", 72, 35, func(r *replayRow) ([]string, error) { return replayPD(r, ConwayPolynomial, laurent) }},
		{"knot_determinant", 72, 35, func(r *replayRow) ([]string, error) { return replayPD(r, KnotDeterminant, one[uint64]) }},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replayExact(t, tc.name, tc.run)
			require(t, r.Rows == tc.rows && r.ErrorRows == tc.errors, r)
		})
	}
}

func torus(t *testing.T, p, q int) PdCode {
	t.Helper()
	letters := make([]int8, 0, (p-1)*q)
	for range q {
		for i := 1; i < p; i++ {
			letters = append(letters, int8(i))
		}
	}
	b, err := NewBraidWord(p, letters)
	require(t, err == nil, err)
	pd, err := BraidClosure(&b)
	require(t, err == nil, err)
	return pd
}

// Given torus diagrams, when invariants run, then torus, substitution and mirror identities hold.
func TestAlexanderPolynomialTorusAndConwayIdentities(t *testing.T) {
	for _, pq := range [][2]int{{2, 3}, {2, 5}, {2, 9}, {3, 4}, {3, 5}} {
		p, q := pq[0], pq[1]
		pd := torus(t, p, q)
		delta, err := AlexanderPolynomial(&pd)
		require(t, err == nil, err)
		factor := func(n int) LaurentPoly {
			v, e := LaurentPolyMonomial(1, int32(n)).CheckedSub(LaurentPolyOne())
			require(t, e == nil, e)
			return v
		}
		lhs, err := delta.Shifted(int32((p - 1) * (q - 1) / 2))
		require(t, err == nil, err)
		lhs, err = lhs.CheckedMul(factor(p))
		require(t, err == nil, err)
		lhs, err = lhs.CheckedMul(factor(q))
		require(t, err == nil, err)
		rhs, err := factor(p * q).CheckedMul(factor(1))
		require(t, err == nil && lhs == rhs, err)
		value, err := delta.Evaluate(1)
		require(t, err == nil && value.Int64() == 1, err)
		for e := int32(-20); e <= 20; e++ {
			require(t, delta.Coefficient(e) == delta.Coefficient(-e), e)
		}
		conway, err := ConwayPolynomial(&pd)
		require(t, err == nil, err)
		power, back := LaurentPolyOne(), LaurentPolyZero()
		for k := int32(0); k <= 10; k++ {
			require(t, conway.Coefficient(2*k+1) == 0, k)
			term, e := power.CheckedScale(conway.Coefficient(2 * k))
			require(t, e == nil, e)
			back, err = back.CheckedAdd(term)
			require(t, err == nil, err)
			power, err = power.CheckedMul(lp(t, -1, []int64{1, -2, 1}))
			require(t, err == nil, err)
		}
		require(t, back == delta, "Conway substitution")
		mirror := pd
		for x := range pd.CrossingCount() {
			mirror, err = mirror.Switched(x)
			require(t, err == nil, err)
		}
		d, err := AlexanderPolynomial(&mirror)
		require(t, err == nil && d == delta, err)
		c, err := ConwayPolynomial(&mirror)
		require(t, err == nil && c == conway, err)
		det, err := KnotDeterminant(&pd)
		require(t, err == nil, err)
		v, err := delta.Evaluate(-1)
		require(t, err == nil && v.Abs(v).Uint64() == det, err)
	}
}

// Given a link or excessive crossings, when knot invariants run, then they reject pd.
func TestKnotDeterminantCrossingLimits(t *testing.T) {
	require(t, MaxAlexanderCrossings == 20, "limit")
	for _, pd := range []PdCode{torus(t, 2, 2), torus(t, 2, 21)} {
		_, err := AlexanderPolynomial(&pd)
		checkInput(t, err, "pd")
		_, err = ConwayPolynomial(&pd)
		checkInput(t, err, "pd")
		_, err = KnotDeterminant(&pd)
		checkInput(t, err, "pd")
		_, err = ArfInvariant(&pd)
		checkInput(t, err, "pd")
	}
}

// Given Conway oracle rows, when Arf runs, then its value is the z^2 coefficient modulo two.
// There is no arf_invariant function row in exact.tsv; reuse independent Conway oracle values.
func TestReplayArfInvariant(t *testing.T) {
	r := replayExact(t, "conway_polynomial", func(r *replayRow) ([]string, error) {
		pd, err := r.PD()
		if err != nil {
			return nil, err
		}
		c, err := exact(r.oracle)
		if err != nil {
			return nil, err
		}
		want := int64(0)
		if len(c) > 0 {
			low := c[0].Int64()
			i := int64(3) - low
			if i >= 1 && i < int64(len(c)) {
				want = c[i].Int64()
			}
		}
		r.oracle = one((want%2 + 2) % 2)[0]
		r.x = "-"
		got, err := ArfInvariant(&pd)
		return one(got), err
	})
	require(t, r.Rows == 72 && r.ErrorRows == 35, r)
}
