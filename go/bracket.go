package knots

// MaxBracketCrossings is the unitless crossing limit for the exponential state sum.
const MaxBracketCrossings = 24

func bracketInternal() error {
	return &NoValueError{"the bracket state or polynomial exceeds its storage"}
}

func stateRoot(parent []int, edge int) int {
	for parent[edge] != edge {
		edge = parent[edge]
	}
	return edge
}

func smoothingState(pd *PdCode, state uint64) (parent [129]int, circles, aCount int) {
	for i := range parent {
		parent[i] = i
	}
	loops, as := 0, 0
	for x, c := range pd.Crossings() {
		allA := state&(1<<x) == 0
		if allA {
			as++
		}
		if !allA {
			c[1], c[3] = c[3], c[1]
		}
		for _, p := range [2][2]uint8{{c[0], c[1]}, {c[2], c[3]}} {
			parent[stateRoot(parent[:], int(p[0]))] = stateRoot(parent[:], int(p[1]))
		}
	}
	for e := 1; e <= pd.EdgeCount(); e++ {
		if parent[e] == e {
			loops++
		}
	}
	circles, aCount = max(1, loops), as
	return parent, circles, aCount
}

// KauffmanBracket returns unitless sum A^(#A-#B)*(-A^2-A^-2)^(loops-1), one circle normalized to 1; InvalidInputError names pd above 24 crossings, NoValueError reports overflow or capacity.
func KauffmanBracket(pd *PdCode) (p LaurentPoly, err error) {
	defer alexRecover(func(e error) { err = e })
	n := pd.CrossingCount()
	if n < 0 || n > MaxBracketCrossings {
		return LaurentPoly{}, &InvalidInputError{"pd", "too many crossings for the bracket state sum"}
	}
	var counts [49][25]int64
	most := 0
	for state := uint64(0); state < 1<<n; state++ {
		_, loops, as := smoothingState(pd, state)
		counts[loops][as]++
		most = max(most, loops)
	}
	delta := alexValue(LaurentPolyFromCoefficients(-2, []int64{-1, 0, 0, 0, -1}))
	power, out := LaurentPolyOne(), LaurentPolyZero()
	for loops := 1; loops <= most; loops++ {
		for as, count := range counts[loops] {
			if count != 0 {
				term := alexValue(power.CheckedScale(count))
				term = alexValue(term.Shifted(2*int32(as) - int32(n)))
				out = alexValue(out.CheckedAdd(&term))
			}
		}
		if loops < most {
			power = alexValue(power.CheckedMul(&delta))
		}
	}
	return out, nil
}

// JonesPolynomial returns unitless (-A^3)^(-w)*<D>, A^k=s^(-k/2), s=t^(1/2); InvalidInputError names pd above 24 crossings, NoValueError reports overflow, odd powers or capacity.
func JonesPolynomial(pd *PdCode) (p LaurentPoly, err error) {
	defer alexRecover(func(e error) { err = e })
	bracket := alexValue(KauffmanBracket(pd))
	alexRequire(!bracket.IsZero(), bracketInternal())
	low, _ := bracket.LowExponent()
	high, _ := bracket.HighExponent()
	w := Writhe(pd)
	start := (3*w - high) / 2
	var coefficients [LaurentTerms]int64
	for i, c := range bracket.Coefficients() {
		if c == 0 {
			continue
		}
		k := low + int32(i) - 3*w
		at := -k/2 - start
		alexRequire(k%2 == 0 && at >= 0 && at < LaurentTerms, bracketInternal())
		if w%2 != 0 {
			mono := LaurentPolyMonomial(c, 0)
			scaled := alexValue(mono.CheckedScale(-1))
			c = scaled.Coefficient(0)
		}
		coefficients[at] = c
	}
	out, e := LaurentPolyFromCoefficients(start, coefficients[:])
	alexRequire(e == nil, bracketInternal())
	return out, nil
}

func extremeState(pd *PdCode, allA bool) (int, bool) {
	state := uint64(0)
	if !allA {
		state = ^state
	}
	parent, circles, _ := smoothingState(pd, state)
	for _, c := range pd.Crossings() {
		other := c[1]
		if allA {
			other = c[2]
		}
		if stateRoot(parent[:], int(c[0])) == stateRoot(parent[:], int(other)) {
			return circles, false
		}
	}
	return circles, true
}

// AllAStateCircles counts circles from (a,b),(c,d) at every crossing; unitless, unknot one, no errors.
func AllAStateCircles(pd *PdCode) int { n, _ := extremeState(pd, true); return n }

// AllBStateCircles counts circles from (a,d),(b,c) at every crossing; unitless, unknot one, no errors.
func AllBStateCircles(pd *PdCode) int { n, _ := extremeState(pd, false); return n }

// IsPlusAdequate tests distinct all-A roots of a and c at every crossing; dimensionless, no errors.
func IsPlusAdequate(pd *PdCode) bool { _, ok := extremeState(pd, true); return ok }

// IsMinusAdequate tests distinct all-B roots of a and b at every crossing; dimensionless, no errors.
func IsMinusAdequate(pd *PdCode) bool { _, ok := extremeState(pd, false); return ok }
