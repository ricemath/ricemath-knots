package knots

import "testing"

// Given bracket and adequacy oracle rows, when evaluated, then all exact coefficients and flags agree.
func TestKauffmanBracketJonesPolynomialAllAStateCirclesAllBStateCirclesIsPlusAdequateIsMinusAdequateReplay(t *testing.T) {
	functions := func([]string) map[string]any {
		return map[string]any{
			"kauffman_bracket": KauffmanBracket, "jones_polynomial": JonesPolynomial,
			"all_a_state_circles": AllAStateCircles, "all_b_state_circles": AllBStateCircles,
			"is_plus_adequate": IsPlusAdequate, "is_minus_adequate": IsMinusAdequate,
		}
	}
	replayPort(t, "testdata/fixtures/exact.tsv", functions, 142)
	replayPort(t, repoPath(t, "tests/data/adequacy.tsv"), functions, 68)
}
