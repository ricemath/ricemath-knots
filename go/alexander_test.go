package knots

import "testing"

// Given oracle rows, when invariants run, then exact values and named errors agree.
func TestReplayAlexanderPolynomial(t *testing.T) {
	for name, run := range map[string]func(*replayRow) ([]string, error){
		"alexander_polynomial": func(r *replayRow) ([]string, error) { return replayPD(r, AlexanderPolynomial, laurent) },
		"conway_polynomial":    func(r *replayRow) ([]string, error) { return replayPD(r, ConwayPolynomial, laurent) },
		"knot_determinant":     func(r *replayRow) ([]string, error) { return replayPD(r, KnotDeterminant, one[uint64]) },
	} {
		r := replayExact(t, name, run)
		require(t, r.Rows == 72 && r.ErrorRows == 35, r)
	}
}

// Given Conway oracle rows, when Arf runs, then it equals the z^2 coefficient modulo two.
func TestReplayArfInvariant(t *testing.T) {
	r := replayExact(t, "conway_polynomial", func(r *replayRow) ([]string, error) {
		c, want := exact(t, r.oracle), int64(0)
		if len(c) > 0 {
			i := 3 - c[0].Int64()
			if i >= 1 && i < int64(len(c)) {
				want = c[i].Int64()
			}
		}
		r.oracle, r.x = one((want%2 + 2) % 2)[0], "-"
		return replayPD(r, ArfInvariant, one[uint8])
	})
	require(t, r.Rows == 72 && r.ErrorRows == 35, r)
}
