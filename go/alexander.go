package knots

import "math/big"

// MaxAlexanderCrossings is the unitless crossing limit for knot invariants.
const MaxAlexanderCrossings = 20

// alexArithmetic checks every intermediate against Rust's signed 128-bit range.
type alexArithmetic struct{ err error }

func (a *alexArithmetic) check(v *big.Int) *big.Int {
	if a.err != nil {
		return big.NewInt(0)
	}
	_, a.err = checkedInt128(v)
	return v
}
func (a *alexArithmetic) add(x, y *big.Int) *big.Int { return a.check(new(big.Int).Add(x, y)) }
func (a *alexArithmetic) sub(x, y *big.Int) *big.Int { return a.check(new(big.Int).Sub(x, y)) }
func (a *alexArithmetic) mul(x, y *big.Int) *big.Int { return a.check(new(big.Int).Mul(x, y)) }
func (a *alexArithmetic) div(x, y *big.Int) *big.Int {
	if a.err != nil {
		return big.NewInt(0)
	}
	if y.Sign() == 0 || new(big.Int).Rem(x, y).Sign() != 0 {
		a.err = &NoValueError{"the determinant division is not exact"}
		return big.NewInt(0)
	}
	return a.check(new(big.Int).Quo(x, y))
}

func alexDeterminant(a *alexArithmetic, m [][]*big.Int) *big.Int {
	n := len(m)
	if n == 0 {
		return big.NewInt(1)
	}
	previous, sign := big.NewInt(1), big.NewInt(1)
	for k := 0; k < n-1; k++ {
		pivotRow := k
		for pivotRow < n && m[pivotRow][k].Sign() == 0 {
			pivotRow++
		}
		if pivotRow == n {
			return big.NewInt(0)
		}
		if pivotRow != k {
			m[k], m[pivotRow] = m[pivotRow], m[k]
			sign = a.sub(big.NewInt(0), sign)
		}
		top, pivot := m[k], m[k][k]
		for i := k + 1; i < n; i++ {
			left := m[i][k]
			for j := k + 1; j < n; j++ {
				product := a.mul(m[i][j], pivot)
				other := a.mul(left, top[j])
				m[i][j] = a.div(a.sub(product, other), previous)
			}
			m[i][k] = big.NewInt(0)
		}
		previous = pivot
	}
	return a.mul(m[n-1][n-1], sign)
}

func alexArcs(pd *PdCode) [41]int {
	var starts [41]bool
	for x := range pd.CrossingCount() {
		r, _ := pd.Roles(x)
		starts[r.UnderOut] = true
	}
	var arcs [41]int
	arc := 0
	for start := 1; start <= pd.EdgeCount(); start++ {
		if !starts[start] {
			continue
		}
		for edge := uint8(start); ; {
			arcs[edge] = arc
			edge, _ = pd.NextEdge(edge)
			if starts[edge] {
				break
			}
		}
		arc++
	}
	return arcs
}

func alexSample(a *alexArithmetic, pd *PdCode, arcs [41]int, t int) *big.Int {
	n := pd.CrossingCount() - 1
	m := make([][]*big.Int, n)
	for x := range m {
		m[x] = make([]*big.Int, n)
		for j := range m[x] {
			m[x][j] = big.NewInt(0)
		}
		r, _ := pd.Roles(x)
		underIn, underOut := t, -1
		if !r.Positive {
			underIn, underOut = -1, t
		}
		for _, term := range []struct {
			edge  uint8
			value int
		}{{r.OverIn, 1 - t}, {r.UnderIn, underIn}, {r.UnderOut, underOut}} {
			c := arcs[term.edge]
			if c < n {
				m[x][c] = a.add(m[x][c], big.NewInt(int64(term.value)))
			}
		}
	}
	return alexDeterminant(a, m)
}

// AlexanderPolynomial returns the exact, unitless symmetric Delta(t), Delta(1)=1.
// InvalidInputError names pd for a link, then for more than 20 crossings.
// NoValueError reports 128-bit intermediate overflow, inexact division or failed normalization.
func AlexanderPolynomial(pd *PdCode) (LaurentPoly, error) {
	if pd.ComponentCount() != 1 {
		return LaurentPoly{}, &InvalidInputError{"pd", "the diagram must be a knot"}
	}
	if pd.CrossingCount() > MaxAlexanderCrossings {
		return LaurentPoly{}, &InvalidInputError{"pd", "too many crossings for the Alexander polynomial"}
	}
	if pd.CrossingCount() == 0 {
		return LaurentPolyOne(), nil
	}
	n := pd.CrossingCount() - 1
	arcs := alexArcs(pd)
	a := &alexArithmetic{}
	d := make([]*big.Int, n+1)
	for k := range d {
		d[k] = alexSample(a, pd, arcs, k)
	}
	for order := 1; order <= n; order++ {
		for j := n; j >= order; j-- {
			d[j] = a.div(a.sub(d[j], d[j-1]), big.NewInt(int64(order)))
		}
	}
	var c [20]*big.Int
	for j := range c {
		c[j] = big.NewInt(0)
	}
	c[0] = d[n]
	for k := n - 1; k >= 0; k-- {
		previous := big.NewInt(0)
		for j, old := range c {
			product := a.mul(old, big.NewInt(int64(k)))
			c[j] = a.sub(previous, product)
			previous = old
		}
		c[0] = a.add(c[0], d[k])
	}
	if a.err != nil {
		return LaurentPoly{}, a.err
	}
	return alexNormalize(a, c)
}

func alexNormalize(a *alexArithmetic, c [20]*big.Int) (LaurentPoly, error) {
	first, last := -1, -1
	sum := big.NewInt(0)
	for j, v := range c {
		if v.Sign() != 0 {
			if first < 0 {
				first = j
			}
			last = j
		}
		sum = a.add(sum, v)
	}
	if a.err != nil {
		return LaurentPoly{}, a.err
	}
	if first < 0 {
		return LaurentPoly{}, polynomialOverflow()
	}
	if (sum.Cmp(big.NewInt(1)) != 0 && sum.Cmp(big.NewInt(-1)) != 0) || (last-first)%2 != 0 {
		return LaurentPoly{}, &NoValueError{"the Alexander minor cannot be normalized"}
	}
	var out [20]int64
	for j := first; j <= last; j++ {
		v := a.mul(c[j], sum)
		if a.err != nil {
			return LaurentPoly{}, a.err
		}
		if !v.IsInt64() {
			return LaurentPoly{}, polynomialOverflow()
		}
		out[j-first] = v.Int64()
	}
	return LaurentPolyFromCoefficients(-int32((last-first)/2), out[:])
}

// ConwayPolynomial returns the exact, unitless nabla(z), Delta(t)=nabla(t^(1/2)-t^(-1/2)).
// Errors match AlexanderPolynomial; NoValueError also reports polynomial storage overflow.
func ConwayPolynomial(pd *PdCode) (LaurentPoly, error) {
	delta, err := AlexanderPolynomial(pd)
	if err != nil {
		return LaurentPoly{}, err
	}
	u, err := LaurentPolyFromCoefficients(0, []int64{2, 0, 1})
	if err != nil {
		return LaurentPoly{}, err
	}
	previous, current := LaurentPolyMonomial(2, 0), u
	result := LaurentPolyMonomial(delta.Coefficient(0), 0)
	high, _ := delta.HighExponent()
	for k := int32(1); k <= high; k++ {
		term, e := current.CheckedScale(delta.Coefficient(k))
		if e != nil {
			return LaurentPoly{}, e
		}
		result, err = result.CheckedAdd(term)
		if err != nil {
			return LaurentPoly{}, err
		}
		next, e := u.CheckedMul(current)
		if e != nil {
			return LaurentPoly{}, e
		}
		next, err = next.CheckedSub(previous)
		if err != nil {
			return LaurentPoly{}, err
		}
		previous, current = current, next
	}
	return result, nil
}

// KnotDeterminant returns the unitless exact |Delta(-1)| as uint64.
// Errors match AlexanderPolynomial; NoValueError also reports evaluation or uint64 overflow.
func KnotDeterminant(pd *PdCode) (uint64, error) {
	delta, err := AlexanderPolynomial(pd)
	if err != nil {
		return 0, err
	}
	value, err := delta.Evaluate(-1)
	if err != nil {
		return 0, err
	}
	value, err = checkedInt128(value.Abs(value))
	if err != nil {
		return 0, err
	}
	if !value.IsUint64() {
		return 0, polynomialOverflow()
	}
	return value.Uint64(), nil
}

// ArfInvariant returns the unitless Conway z^2 coefficient modulo two, in {0,1}.
// Errors match ConwayPolynomial, including InvalidInputError naming pd and NoValueError.
func ArfInvariant(pd *PdCode) (uint8, error) {
	c, err := ConwayPolynomial(pd)
	if err != nil {
		return 0, err
	}
	return uint8((c.Coefficient(2)%2 + 2) % 2), nil
}
