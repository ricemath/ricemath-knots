package knots

import "testing"

// Given oracle diagrams, when knot invariants run, then exact values and named errors agree.
func TestReplayAlexanderPolynomial(t *testing.T) {
	for name, f := range map[string]any{"alexander_polynomial": AlexanderPolynomial, "conway_polynomial": ConwayPolynomial, "knot_determinant": KnotDeterminant} {
		r := replayExact(t, name, f)
		require(t, r.Rows == 72 && r.ErrorRows == 35, r)
	}
}

// Given Conway oracle rows, when Arf runs, then it equals the z^2 coefficient modulo two.
func TestReplayArfInvariant(t *testing.T) {
	r := replayExact(t, "conway_polynomial", func(p *PdCode) (LaurentPoly, error) {
		c, e := ConwayPolynomial(p)
		got, err := ArfInvariant(p)
		require(t, (e == nil) == (err == nil), err)
		require(t, e != nil || got == uint8((c.Coefficient(2)%2+2)%2), got)
		return c, e
	})
	require(t, r.Rows == 72 && r.ErrorRows == 35, r)
}
