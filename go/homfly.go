package knots

// MaxHomflyCrossings is the dimensionless crossing limit for HomflyPolynomial.
const MaxHomflyCrossings = 20

type homflyWeight struct {
	coefficient int64
	v, z        int32
}

// HomflyPolynomial returns unitless P: v^-1 P(L+) - v P(L-) = z P(L0), P(unknot)=1.
// InvalidInputError names pd above 20 crossings; NoValueError reports overflow or window limits.
func HomflyPolynomial(pd *PdCode) (p Poly2, err error) {
	defer alexRecover(func(e error) { err = e })
	if pd.CrossingCount() > MaxHomflyCrossings {
		return Poly2{}, &InvalidInputError{"pd", "more than MAX_HOMFLY_CROSSINGS crossings"}
	}
	acc := Poly2Zero()
	homflyDescend(pd, homflyWeight{coefficient: 1}, 0, &acc)
	return acc, nil
}

// BraidIndexLowerBound returns unitless span_v(P)/2+1; HomflyPolynomial errors propagate.
// An absent v range returns NoValueError.
func BraidIndexLowerBound(pd *PdCode) (int, error) {
	p, err := HomflyPolynomial(pd)
	if err != nil {
		return 0, err
	}
	lo, hi, ok := p.VRange()
	if !ok {
		return 0, &NoValueError{"HOMFLY-PT polynomial has no v range"}
	}
	return int((hi-lo)/2) + 1, nil
}

func homflyDescend(pd *PdCode, w homflyWeight, extra int, acc *Poly2) {
	x := homflyFirstBad(pd)
	if x < 0 {
		homflyAddUnlink(w, pd.ComponentCount(), extra, acc)
		return
	}
	r, ok := pd.Roles(x)
	alexRequire(ok, polynomialOverflow())
	switched := alexValue(pd.Switched(x))
	delta := int32(2)
	if !r.Positive {
		delta = -2
	}
	// Exponent sums and circle counts are bounded by the 20-crossing input.
	switchedWeight := homflyWeight{w.coefficient, w.v + delta, w.z}
	homflyDescend(&switched, switchedWeight, extra, acc)
	smoothed, circles, err := pd.Smoothed(x)
	alexRequire(err == nil, err)
	w.v += delta / 2
	if !r.Positive {
		w.coefficient = -w.coefficient
	}
	w.z++
	homflyDescend(&smoothed, w, extra+circles, acc)
}

func homflyProduct(a, b int64) int64 {
	var product int64
	err := accumulateCoefficient(&product, a, b)
	alexRequire(err == nil, err)
	return product
}

func homflyAddUnlink(w homflyWeight, components, extra int, acc *Poly2) {
	degree := components + extra - 1
	if degree < 0 || degree > 2*MaxHomflyCrossings {
		panic(polynomialOverflow())
	}
	sign := int64(1)
	for j := 0; j <= degree; j++ {
		coefficient := homflyProduct(homflyProduct(w.coefficient, homflyBinomial(degree, j)), sign)
		err := acc.AddTerm(coefficient, w.v+int32(2*j)-int32(degree), w.z-int32(degree))
		alexRequire(err == nil, err)
		sign = -sign
	}
}

func homflyBinomial(n, k int) int64 {
	value := int64(1)
	for i := 0; i < min(k, n-k); i++ {
		product, denominator := homflyProduct(value, int64(n-i)), int64(i+1)
		alexRequire(product%denominator == 0, polynomialOverflow())
		value = product / denominator
	}
	return value
}

func homflyFirstBad(pd *PdCode) int {
	if pd.CrossingCount() == 0 {
		return -1
	}
	var cross [2*MaxHomflyCrossings + 1]int
	var under [2*MaxHomflyCrossings + 1]bool
	for i := range cross {
		cross[i] = -1
	}
	for x := 0; x < pd.CrossingCount(); x++ {
		r, ok := pd.Roles(x)
		alexRequire(ok, polynomialOverflow())
		cross[r.UnderIn], under[r.UnderIn] = x, true
		cross[r.OverIn] = x
	}
	var seen [MaxHomflyCrossings]bool
	for component := 0; component < pd.ComponentCount(); component++ {
		start := uint8(1)
		for ; int(start) <= pd.EdgeCount(); start++ {
			if c, ok := pd.ComponentOf(start); ok && c == component {
				break
			}
		}
		alexRequire(int(start) <= pd.EdgeCount(), polynomialOverflow())
		for edge := start; ; {
			x := cross[edge]
			if x >= 0 && !seen[x] {
				seen[x] = true
				if under[edge] {
					return x
				}
			}
			next, ok := pd.NextEdge(edge)
			alexRequire(ok, polynomialOverflow())
			edge = next
			if edge == start {
				break
			}
		}
	}
	return -1
}
