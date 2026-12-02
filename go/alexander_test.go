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

// Given Conway oracle rows, when Arf runs, then its value is the z^2 coefficient modulo two.
// There is no arf_invariant function row in exact.tsv; reuse independent Conway oracle values.
func TestReplayArfInvariant(t *testing.T) {
	r := replayExact(t, "conway_polynomial", func(r *replayRow) ([]string, error) {
		pd, err := r.PD()
		if err != nil {
			return nil, err
		}
		c := exact(t, r.oracle)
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
