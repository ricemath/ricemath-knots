package knots

import "testing"

// Given braid oracle rows, when closure and exponent sum run, then values and errors agree.
func TestReplayBraidClosureAndExponentSum(t *testing.T) {
	r := replayExact(t, "braid_closure", func(r *replayRow) ([]string, error) { return replayBraid(r, BraidClosure, pd) })
	require(t, r.Rows == 69 && r.ErrorRows == 8, r)
	r = replayExact(t, "exponent_sum", func(r *replayRow) ([]string, error) {
		return replayBraid(r, func(b *BraidWord) (int32, error) { return ExponentSum(b), nil }, one[int32])
	})
	require(t, r.Rows == 69 && r.ErrorRows == 5, r)
}
