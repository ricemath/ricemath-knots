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

func stateJoin(parent []int, a, b uint8) int {
	x, y := stateRoot(parent, int(a)), stateRoot(parent, int(b))
	if x == y {
		return 0
	}
	parent[max(x, y)] = min(x, y)
	return 1
}

func statePairs(c [4]uint8, allA bool) [2][2]uint8 {
	if allA {
		return [2][2]uint8{{c[0], c[1]}, {c[2], c[3]}}
	}
	return [2][2]uint8{{c[0], c[3]}, {c[1], c[2]}}
}

func smoothingState(pd *PdCode, state uint64) ([129]int, int, int) {
	var parent [129]int
	for i := range parent {
		parent[i] = i
	}
	loops, as := pd.EdgeCount(), 0
	for x, c := range pd.Crossings() {
		allA := state&(1<<x) == 0
		if allA {
			as++
		}
		for _, p := range statePairs(c, allA) {
			loops -= stateJoin(parent[:], p[0], p[1])
		}
	}
	return parent, max(1, loops), as
}

// KauffmanBracket returns sum A^(#A-#B)*(-A^2-A^-2)^(loops-1), one circle normalized to 1.
// Powers and coefficients are dimensionless. InvalidInputError names pd above 24 crossings;
// NoValueError reports intermediate integer overflow or polynomial capacity.
func KauffmanBracket(pd *PdCode) (p LaurentPoly, err error) {
	defer alexRecover(&err)
	n := pd.CrossingCount()
	if n < 0 || n > MaxBracketCrossings {
		return LaurentPoly{}, &InvalidInputError{"pd", "too many crossings for the bracket state sum"}
	}
	if n == 0 {
		return LaurentPolyOne(), nil
	}
	// Each count is at most 2^24, so accumulation fits int64.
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
				out = alexValue(out.CheckedAdd(term))
			}
		}
		if loops < most {
			power = alexValue(power.CheckedMul(delta))
		}
	}
	return out, nil
}

// JonesPolynomial returns (-A^3)^(-w)*<D> with A^k replaced by s^(-k/2), s=t^(1/2).
// Exponents are dimensionless s powers. InvalidInputError names pd above 24 crossings;
// NoValueError reports overflow, odd normalized powers, or polynomial capacity.
func JonesPolynomial(pd *PdCode) (p LaurentPoly, err error) {
	defer alexRecover(&err)
	bracket := alexValue(KauffmanBracket(pd))
	low, ok := bracket.LowExponent()
	if !ok {
		return LaurentPoly{}, bracketInternal()
	}
	high, ok := bracket.HighExponent()
	if !ok {
		return LaurentPoly{}, bracketInternal()
	}
	w := Writhe(pd)
	start := (3*w - high) / 2
	var coefficients [LaurentTerms]int64
	for i, c := range bracket.Coefficients() {
		if c == 0 {
			continue
		}
		k := low + int32(i) - 3*w
		at := -k/2 - start
		if k%2 != 0 || at < 0 || at >= LaurentTerms {
			return LaurentPoly{}, bracketInternal()
		}
		if w%2 != 0 {
			c = alexValue(LaurentPolyMonomial(c, 0).CheckedScale(-1)).Coefficient(0)
		}
		coefficients[at] = c
	}
	out, e := LaurentPolyFromCoefficients(start, coefficients[:])
	if e != nil {
		return LaurentPoly{}, bracketInternal()
	}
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
			return max(1, circles), false
		}
	}
	return max(1, circles), true
}

// AllAStateCircles counts circles from (a,b),(c,d) at every crossing; unitless, unknot one, no errors.
func AllAStateCircles(pd *PdCode) int { n, _ := extremeState(pd, true); return n }

// AllBStateCircles counts circles from (a,d),(b,c) at every crossing; unitless, unknot one, no errors.
func AllBStateCircles(pd *PdCode) int { n, _ := extremeState(pd, false); return n }

// IsPlusAdequate tests distinct all-A roots of a and c at every crossing; dimensionless, no errors.
func IsPlusAdequate(pd *PdCode) bool { _, ok := extremeState(pd, true); return ok }

// IsMinusAdequate tests distinct all-B roots of a and b at every crossing; dimensionless, no errors.
func IsMinusAdequate(pd *PdCode) bool { _, ok := extremeState(pd, false); return ok }
