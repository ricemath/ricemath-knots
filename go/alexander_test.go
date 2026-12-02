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

func mustPolynomial(t *testing.T) func(LaurentPoly, error) LaurentPoly {
	t.Helper()
	return func(p LaurentPoly, err error) LaurentPoly { t.Helper(); require(t, err == nil, err); return p }
}

// Given torus diagrams, when invariants run, then torus, substitution and mirror identities hold.
func TestAlexanderPolynomialTorusAndConwayIdentities(t *testing.T) {
	must := mustPolynomial(t)
	for _, pq := range [][2]int32{{2, 3}, {2, 5}, {2, 9}, {3, 4}, {3, 5}} {
		p, q := pq[0], pq[1]
		pd := torus(t, int(p), int(q))
		delta := must(AlexanderPolynomial(&pd))
		factor := func(n int32) LaurentPoly { return must(LaurentPolyMonomial(1, n).CheckedSub(LaurentPolyOne())) }
		lhs := must(must(must(delta.Shifted((p - 1) * (q - 1) / 2)).CheckedMul(factor(p))).CheckedMul(factor(q)))
		require(t, lhs == must(factor(p*q).CheckedMul(factor(1))), "torus formula")
		value, err := delta.Evaluate(1)
		require(t, err == nil && value.Int64() == 1, err)
		for e := int32(-20); e <= 20; e++ {
			require(t, delta.Coefficient(e) == delta.Coefficient(-e), e)
		}
		conway := must(ConwayPolynomial(&pd))
		power, back := LaurentPolyOne(), LaurentPolyZero()
		for k := int32(0); k <= 10; k++ {
			require(t, conway.Coefficient(2*k+1) == 0, k)
			back = must(back.CheckedAdd(must(power.CheckedScale(conway.Coefficient(2 * k)))))
			power = must(power.CheckedMul(lp(t, -1, []int64{1, -2, 1})))
		}
		require(t, back == delta, "Conway substitution")
		mirror := pd
		for x := range pd.CrossingCount() {
			mirror, err = mirror.Switched(x)
			require(t, err == nil, err)
		}
		require(t, must(AlexanderPolynomial(&mirror)) == delta && must(ConwayPolynomial(&mirror)) == conway, "mirror")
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
