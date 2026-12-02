package knots

// MaxHomflyCrossings is the dimensionless crossing limit for HomflyPolynomial.
const MaxHomflyCrossings = 20

type homflyWeight struct {
	coefficient int64
	v, z        int32
}

// HomflyPolynomial returns dimensionless P(v,z), with v^-1 P(L+) - v P(L-) = z P(L0)
// and P(unknot)=1. InvalidInputError names pd above 20 crossings; NoValueError
// reports coefficient overflow or exponents outside the Poly2 window.
func HomflyPolynomial(pd *PdCode) (Poly2, error) {
	if pd.CrossingCount() > MaxHomflyCrossings {
		return Poly2{}, &InvalidInputError{"pd", "more than MAX_HOMFLY_CROSSINGS crossings"}
	}
	acc := Poly2Zero()
	if err := homflyDescend(pd, homflyWeight{coefficient: 1}, 0, &acc); err != nil {
		return Poly2{}, err
	}
	return acc, nil
}

// BraidIndexLowerBound returns span_v(P)/2+1, a dimensionless lower bound on strands.
// InvalidInputError (pd) and NoValueError propagate from HomflyPolynomial;
// an absent v range also returns NoValueError.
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

func homflyDescend(pd *PdCode, w homflyWeight, extra int, acc *Poly2) error {
	x, err := homflyFirstBad(pd)
	if err != nil {
		return err
	}
	if x < 0 {
		return homflyAddUnlink(w, pd.ComponentCount(), extra, acc)
	}
	r, ok := pd.Roles(x)
	if !ok {
		return polynomialOverflow()
	}
	switched, err := pd.Switched(x)
	if err != nil {
		return err
	}
	delta := int32(2)
	if !r.Positive {
		delta = -2
	}
	// Exponent sums and circle counts are bounded by the 20-crossing input.
	switchedWeight := w
	switchedWeight.v += delta
	if err = homflyDescend(&switched, switchedWeight, extra, acc); err != nil {
		return err
	}
	smoothed, circles, err := pd.Smoothed(x)
	if err != nil {
		return err
	}
	if r.Positive {
		w.v++
	} else {
		w.v--
		w.coefficient = -w.coefficient
	}
	w.z++
	return homflyDescend(&smoothed, w, extra+circles, acc)
}

func homflyAddUnlink(w homflyWeight, components, extra int, acc *Poly2) error {
	degree := components + extra - 1
	if degree < 0 || degree > 2*MaxHomflyCrossings {
		return polynomialOverflow()
	}
	sign := int64(1)
	for j := 0; j <= degree; j++ {
		choose, err := homflyBinomial(degree, j)
		if err != nil {
			return err
		}
		coefficient := int64(0)
		if err = accumulateCoefficient(&coefficient, w.coefficient, choose); err != nil {
			return err
		}
		signed := int64(0)
		if err = accumulateCoefficient(&signed, coefficient, sign); err != nil {
			return err
		}
		if err = acc.AddTerm(signed, w.v+int32(2*j)-int32(degree), w.z-int32(degree)); err != nil {
			return err
		}
		sign = -sign
	}
	return nil
}

func homflyBinomial(n, k int) (int64, error) {
	k = min(k, n-k)
	value := int64(1)
	for i := 0; i < k; i++ {
		product := int64(0)
		if err := accumulateCoefficient(&product, value, int64(n-i)); err != nil {
			return 0, err
		}
		denominator := int64(i + 1)
		if product%denominator != 0 {
			return 0, polynomialOverflow()
		}
		value = product / denominator
	}
	return value, nil
}

func homflyFirstBad(pd *PdCode) (int, error) {
	if pd.CrossingCount() == 0 {
		return -1, nil
	}
	var cross [2*MaxHomflyCrossings + 1]int
	var under [2*MaxHomflyCrossings + 1]bool
	for i := range cross {
		cross[i] = -1
	}
	for x := 0; x < pd.CrossingCount(); x++ {
		r, ok := pd.Roles(x)
		if !ok {
			return -1, polynomialOverflow()
		}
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
		if int(start) > pd.EdgeCount() {
			return -1, polynomialOverflow()
		}
		for edge := start; ; {
			x := cross[edge]
			if x >= 0 && !seen[x] {
				seen[x] = true
				if under[edge] {
					return x, nil
				}
			}
			next, ok := pd.NextEdge(edge)
			if !ok {
				return -1, polynomialOverflow()
			}
			edge = next
			if edge == start {
				break
			}
		}
	}
	return -1, nil
}
