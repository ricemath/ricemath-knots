package knots

import (
	"math/big"
	"strings"
	"testing"
)

// Given oracle diagrams, when knot invariants run, then exact values and named errors agree.
func TestReplayAlexanderPolynomial(t *testing.T) {
	for name, f := range map[string]any{"alexander_polynomial": AlexanderPolynomial, "conway_polynomial": ConwayPolynomial, "knot_determinant": KnotDeterminant} {
		r := replayExact(t, name, f)
		require(t, r.Rows == 72 && r.ErrorRows == 35, r)
	}
}

// Given Conway oracle rows, when Arf runs, then it equals the z^2 coefficient modulo two.
func TestReplayArfInvariant(t *testing.T) {
	replay(t, func(row []string) {
		if row[0] != "conway_polynomial" {
			return
		}
		got, err := replayCall(t, row, ArfInvariant)
		if row[5] != "-" {
			require(t, errorOK(row[5], err), err)
			return
		}
		text := row[6]
		if text == "-" {
			text = ""
		}
		c, want := parse[[]*big.Int](t, "["+strings.ReplaceAll(text, ";", ",")+"]"), int64(0)
		if len(c) > 0 {
			i := 3 - c[0].Int64()
			if i >= 1 && i < int64(len(c)) {
				want = c[i].Int64()
			}
		}
		require(t, err == nil && got[0] == vectors((want%2 + 2) % 2)[0], row[1])
	})
}
