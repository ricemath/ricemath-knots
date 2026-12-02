package knots

import "testing"

// Given braid oracle rows, when closure and exponent sum run, then exact values and errors agree.
func TestReplayBraidClosureAndExponentSum(t *testing.T) {
	for _, tc := range []struct {
		name   string
		errors int
		run    func(*replayRow) ([]string, error)
	}{
		{"braid_closure", 8, func(r *replayRow) ([]string, error) { return replayBraid(r, BraidClosure, pd) }},
		{"exponent_sum", 5, func(r *replayRow) ([]string, error) {
			return replayBraid(r, func(b *BraidWord) (int32, error) { return ExponentSum(b), nil }, one[int32])
		}},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r := replayExact(t, tc.name, tc.run)
			require(t, r.Rows == 69 && r.ErrorRows == tc.errors, r)
		})
	}
}

// Given untouched strand positions, when closure runs, then it rejects b.
func TestBraidClosureRefusals(t *testing.T) {
	for _, tc := range []struct {
		n int
		w []int8
	}{{2, nil}, {3, []int8{1, 1}}, {4, []int8{1, 2, 1}}} {
		b, err := NewBraidWord(tc.n, tc.w)
		require(t, err == nil, err)
		_, err = BraidClosure(&b)
		checkInput(t, err, "b")
	}
}
