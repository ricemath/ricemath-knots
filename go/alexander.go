package knots

import (
	"math/big"
	"slices"
)

// MaxAlexanderCrossings is the unitless crossing limit for knot invariants.
const MaxAlexanderCrossings = 20

func alexValue[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

func alexRecover(assign func(error)) {
	switch p := recover().(type) {
	case nil:
	case *InvalidInputError:
		assign(p)
	case *NoValueError:
		assign(p)
	default:
		panic(p)
	}
}

func alexRequire(ok bool, err error) {
	if !ok {
		panic(err)
	}
}

func alexCheck(v *big.Int) *big.Int  { return alexValue(checkedInt128(v)) }
func alexAdd(x, y *big.Int) *big.Int { return alexCheck(new(big.Int).Add(x, y)) }
func alexSub(x, y *big.Int) *big.Int { return alexCheck(new(big.Int).Sub(x, y)) }
func alexMul(x, y *big.Int) *big.Int { return alexCheck(new(big.Int).Mul(x, y)) }
func alexDiv(x, y *big.Int) *big.Int {
	alexRequire(y.Sign() != 0 && new(big.Int).Rem(x, y).Sign() == 0, &NoValueError{"the determinant division is not exact"})
	return alexCheck(new(big.Int).Quo(x, y))
}

func alexDeterminant(m [][19]big.Int) *big.Int {
	n := len(m)
	if n == 0 {
		return big.NewInt(1)
	}
	previous, sign := big.NewInt(1), big.NewInt(1)
	for k := 0; k < n-1; k++ {
		pivotRow := slices.IndexFunc(m[k:], func(row [19]big.Int) bool { return row[k].Sign() != 0 })
		if pivotRow < 0 {
			return big.NewInt(0)
		}
		pivotRow += k
		if pivotRow != k {
			m[k], m[pivotRow] = m[pivotRow], m[k]
			sign = alexSub(big.NewInt(0), sign)
		}
		top, pivot := m[k], &m[k][k]
		for i := k + 1; i < n; i++ {
			left := &m[i][k]
			for j := k + 1; j < n; j++ {
				m[i][j] = *alexDiv(alexSub(alexMul(&m[i][j], pivot), alexMul(left, &top[j])), previous)
			}
			m[i][k] = big.Int{}
		}
		previous = pivot
	}
	return alexMul(&m[n-1][n-1], sign)
}

func alexArcs(pd *PdCode) [41]int {
	var starts [41]int
	for x := range pd.CrossingCount() {
		r, _ := pd.Roles(x)
		starts[r.UnderOut] = 1
	}
	var arcs [41]int
	arc := pd.CrossingCount() - 1
	for e := 1; e <= pd.EdgeCount(); e++ {
		arc = (arc + starts[e]) % pd.CrossingCount()
		arcs[e] = arc
	}
	return arcs
}

func alexSample(pd *PdCode, arcs *[41]int, t int) *big.Int {
	n := pd.CrossingCount() - 1
	m := make([][19]big.Int, n)
	for x := range m {
		r, _ := pd.Roles(x)
		underIn, underOut := t, -1
		if !r.Positive {
			underIn, underOut = -1, t
		}
		for _, term := range [][2]int{{int(r.OverIn), 1 - t}, {int(r.UnderIn), underIn}, {int(r.UnderOut), underOut}} {
			c := arcs[term[0]]
			if c < n {
				m[x][c] = *alexAdd(&m[x][c], big.NewInt(int64(term[1])))
			}
		}
	}
	return alexDeterminant(m)
}

// AlexanderPolynomial returns unitless symmetric Delta(t), Delta(1)=1; InvalidInputError names pd for links or more than 20 crossings; NoValueError reports checked arithmetic or normalization failure.
func AlexanderPolynomial(pd *PdCode) (p LaurentPoly, err error) {
	defer alexRecover(func(e error) { err = e })
	return alexander(pd), nil
}

func alexander(pd *PdCode) LaurentPoly {
	alexRequire(pd.ComponentCount() == 1, &InvalidInputError{"pd", "the diagram must be a knot"})
	alexRequire(pd.CrossingCount() <= MaxAlexanderCrossings, &InvalidInputError{"pd", "too many crossings for the Alexander polynomial"})
	if pd.CrossingCount() == 0 {
		return LaurentPolyOne()
	}
	n := pd.CrossingCount() - 1
	arcs := alexArcs(pd)
	d := make([]*big.Int, n+1)
	for k := range d {
		d[k] = alexSample(pd, &arcs, k)
	}
	for order := 1; order <= n; order++ {
		for j := n; j >= order; j-- {
			d[j] = alexDiv(alexSub(d[j], d[j-1]), big.NewInt(int64(order)))
		}
	}
	var c [20]big.Int
	c[0] = *d[n]
	for k := n - 1; k >= 0; k-- {
		previous := big.NewInt(0)
		for j := range &c {
			old := c[j]
			c[j] = *alexSub(previous, alexMul(&old, big.NewInt(int64(k))))
			previous = &old
		}
		c[0] = *alexAdd(&c[0], d[k])
	}
	return alexNormalize(&c)
}

func alexNormalize(c *[20]big.Int) LaurentPoly {
	sum := big.NewInt(0)
	for i := range c {
		sum = alexAdd(sum, &c[i])
	}
	var out [20]int64
	for j := range c {
		v := alexMul(&c[j], sum)
		alexRequire(v.IsInt64(), polynomialOverflow())
		out[j] = v.Int64()
	}
	result := alexValue(LaurentPolyFromCoefficients(0, out[:]))
	low, nonzero := result.LowExponent()
	high, _ := result.HighExponent()
	alexRequire(nonzero && (sum.Cmp(big.NewInt(1)) == 0 || sum.Cmp(big.NewInt(-1)) == 0) && (high-low)%2 == 0, &NoValueError{"the Alexander minor cannot be normalized"})
	return alexValue(result.Shifted(-(high + low) / 2))
}

// ConwayPolynomial returns unitless nabla(z), Delta(t)=nabla(t^(1/2)-t^(-1/2)); errors match AlexanderPolynomial, including polynomial overflow.
func ConwayPolynomial(pd *PdCode) (p LaurentPoly, err error) {
	defer alexRecover(func(e error) { err = e })
	delta := alexander(pd)
	u := alexValue(LaurentPolyFromCoefficients(0, []int64{2, 0, 1}))
	previous, current := LaurentPolyMonomial(2, 0), u
	result := LaurentPolyMonomial(delta.Coefficient(0), 0)
	high, _ := delta.HighExponent()
	for k := int32(1); k <= high; k++ {
		scaled := alexValue(current.CheckedScale(delta.Coefficient(k)))
		result = alexValue(result.CheckedAdd(&scaled))
		product := alexValue(u.CheckedMul(&current))
		next := alexValue(product.CheckedSub(&previous))
		previous, current = current, next
	}
	return result, nil
}

// KnotDeterminant returns unitless |Delta(-1)|; errors match AlexanderPolynomial, including evaluation and uint64 overflow.
func KnotDeterminant(pd *PdCode) (v uint64, err error) {
	defer alexRecover(func(e error) { err = e })
	poly := alexander(pd)
	value := alexValue(poly.Evaluate(-1))
	value = alexValue(checkedInt128(value.Abs(value)))
	alexRequire(value.IsUint64(), polynomialOverflow())
	return value.Uint64(), nil
}

// ArfInvariant returns unitless Conway z^2 coefficient modulo two, in {0,1}; errors match ConwayPolynomial.
func ArfInvariant(pd *PdCode) (uint8, error) {
	p, err := ConwayPolynomial(pd)
	c := p.Coefficient(2)
	return uint8((c%2 + 2) % 2), err
}
