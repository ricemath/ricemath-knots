package knots

// Mirror switches every crossing, preserving dimensionless labels and orientation.
// Every valid diagram is accepted; there are no errors.
func Mirror(pd *PdCode) PdCode {
	out := *pd
	for x := 0; x < out.CrossingCount(); x++ {
		if changed, err := out.Switched(x); err == nil {
			out = changed
		}
	}
	return out
}

// SeifertCircleCount counts classes after joining under-in to over-out and over-in
// to under-out. The dimensionless unknot count is one; there are no errors.
func SeifertCircleCount(pd *PdCode) int {
	if pd.CrossingCount() == 0 {
		return 1
	}
	var parent [129]uint8
	for i := range parent {
		parent[i] = uint8(i)
	}
	for x := 0; x < pd.CrossingCount(); x++ {
		if r, ok := pd.Roles(x); ok {
			parent[moveRoot(&parent, r.UnderIn)] = moveRoot(&parent, r.OverOut)
			parent[moveRoot(&parent, r.OverIn)] = moveRoot(&parent, r.UnderOut)
		}
	}
	count := 0
	for e := 1; e <= pd.EdgeCount(); e++ {
		if int(moveRoot(&parent, uint8(e))) == e {
			count++
		}
	}
	return count
}

func moveRoot(parent *[129]uint8, e uint8) uint8 {
	for parent[e] != e {
		e = parent[e]
	}
	return e
}

// IsAlternating tests whether each edge has one under end and one over end.
// The dimensionless predicate is true for the unknot; there are no errors.
func IsAlternating(pd *PdCode) bool {
	var under, over [129]uint8
	for _, c := range pd.Crossings() {
		under[c[0]]++
		over[c[1]]++
		under[c[2]]++
		over[c[3]]++
	}
	for e := 1; e <= pd.EdgeCount(); e++ {
		if under[e] != 1 || over[e] != 1 {
			return false
		}
	}
	return true
}

func moveIsKink(pd *PdCode, x int) bool {
	r, ok := pd.Roles(x)
	return ok && (r.UnderOut == r.OverIn || r.OverOut == r.UnderIn)
}

// KinkCount counts crossings with under-out=over-in or over-out=under-in.
// The count is dimensionless and zero for the unknot; there are no errors.
func KinkCount(pd *PdCode) int {
	count := 0
	for x := 0; x < pd.CrossingCount(); x++ {
		if moveIsKink(pd, x) {
			count++
		}
	}
	return count
}

// RemoveKinks repeatedly smooths the first kink and drops its loop, accumulating
// max(extra-1,0) crossing-free circles. Counts are dimensionless; Smoothed errors propagate.
// With no crossing left, the returned unknot represents one of the remaining circles.
func RemoveKinks(pd *PdCode) (PdCode, int, error) {
	current, circles := *pd, 0
	for {
		x := 0
		for x < current.CrossingCount() && !moveIsKink(&current, x) {
			x++
		}
		if x == current.CrossingCount() {
			return current, circles, nil
		}
		next, extra, err := current.Smoothed(x)
		if err != nil {
			return PdCode{}, 0, err
		}
		circles += max(extra-1, 0)
		current = next
	}
}
