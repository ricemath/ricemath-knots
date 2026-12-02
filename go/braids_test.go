package knots

import "testing"

// Given braid oracle rows, when functions run, then exact values and named errors agree.
func TestReplayBraidClosureAndExponentSum(t *testing.T) {
	for name, f := range map[string]any{"braid_closure": BraidClosure, "exponent_sum": ExponentSum} {
		r := replayExact(t, name, f)
		want := 5
		if name == "braid_closure" {
			want = 8
		}
		require(t, r.Rows == 69 && r.ErrorRows == want, r)
	}
}
