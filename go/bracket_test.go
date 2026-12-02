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
