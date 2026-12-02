package knots

// ComponentCount returns the unitless number of link components, one for the unknot; no errors.
func ComponentCount(pd *PdCode) int { return pd.ComponentCount() }

// Writhe returns the unitless sum of crossing signs; no errors for a validated diagram.
func Writhe(pd *PdCode) int32 {
	var sum int32
	for x := range pd.CrossingCount() {
		sum += 2*int32(pd.positive>>x&1) - 1
	}
	return sum
}

// LinkingNumber returns the unitless half-sum of crossing signs between i,j; InvalidInputError names i first, then j for an invalid or repeated index.
func LinkingNumber(pd *PdCode, i, j int) (int32, error) {
	c := pd.ComponentCount()
	if i < 0 || i >= c {
		return 0, &InvalidInputError{"i", "must be below the component count"}
	}
	if j < 0 || j >= c || j == i {
		return 0, &InvalidInputError{"j", "must be below the component count and differ from i"}
	}
	var sum int32
	for x := 0; x < pd.CrossingCount(); x++ {
		r, _ := pd.Roles(x)
		u, _ := pd.ComponentOf(r.UnderIn)
		o, _ := pd.ComponentOf(r.OverIn)
		if u == i && o == j || u == j && o == i {
			sum += 2*int32(pd.positive>>x&1) - 1
		}
	}
	return sum / 2, nil
}
