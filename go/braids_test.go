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

func cycles(b BraidWord) int {
	perm := make([]int, b.Strands())
	for i := range perm {
		perm[i] = i
	}
	for _, l := range b.Letters() {
		i := int(l)
		if i < 0 {
			i = -i
		}
		perm[i-1], perm[i] = perm[i], perm[i-1]
	}
	seen := make([]bool, len(perm))
	count := 0
	for s := range perm {
		if !seen[s] {
			count++
		}
		for x := s; !seen[x]; x = perm[x] {
			seen[x] = true
		}
	}
	return count
}

// Given braid words, when closures are built, then signs, permutation cycles, mirrors and conjugation agree.
func TestBraidClosureProperties(t *testing.T) {
	for _, tc := range []struct {
		n int
		w []int8
	}{
		{2, []int8{1, 1, 1}}, {3, []int8{1, -2, 1, -2}}, {3, []int8{1, 2, 1, 2, 1, 2, 1, 2}},
		{4, []int8{1, -2, 3, 3, -1, 2, 2}}, {5, []int8{4, 3, 2, 1, -1, -2, 3, 4, 4}},
		{16, []int8{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}},
	} {
		b, err := NewBraidWord(tc.n, tc.w)
		require(t, err == nil, err)
		p, err := BraidClosure(&b)
		require(t, err == nil, err)
		writhe := func(p PdCode) int32 {
			var v int32
			for i := range p.CrossingCount() {
				s, _ := p.Sign(i)
				v += int32(s)
			}
			return v
		}
		require(t, writhe(p) == ExponentSum(&b) && p.ComponentCount() == cycles(b), "closure invariants")
		m := make([]int8, len(tc.w))
		sw := p
		for i, l := range tc.w {
			m[i] = -l
			sw, err = sw.Switched(i)
			require(t, err == nil, err)
		}
		mb, err := NewBraidWord(tc.n, m)
		require(t, err == nil, err)
		mp, err := BraidClosure(&mb)
		require(t, err == nil && mp == sw, err)
		conj := append([]int8{1}, tc.w...)
		conj = append(conj, -1)
		cb, err := NewBraidWord(tc.n, conj)
		require(t, err == nil, err)
		cp, err := BraidClosure(&cb)
		require(t, err == nil, err)
		require(t, writhe(cp) == writhe(p) && cp.ComponentCount() == p.ComponentCount(), "conjugation")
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
