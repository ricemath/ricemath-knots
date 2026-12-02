package knots

import (
	"math/big"
	"slices"
)

// MaxAlexanderCrossings is the unitless crossing limit for knot invariants.
const MaxAlexanderCrossings = 20

// alexFault confines checked arithmetic failures to one computation.
type alexFault struct{ error }

func alexValue[V any](v V, err error) V {
	if err != nil {
		panic(alexFault{err})
	}
	return v
}

func alexTry[V any](f func() V) (v V, err error) {
	defer func() {
		if p := recover(); p != nil {
			if fault, ok := p.(alexFault); ok {
				err = fault.error
			} else {
				panic(p)
			}
		}
	}()
	return f(), nil
}

type alexArithmetic struct{}

func (*alexArithmetic) check(v *big.Int) *big.Int    { return alexValue(checkedInt128(v)) }
func (a *alexArithmetic) add(x, y *big.Int) *big.Int { return a.check(new(big.Int).Add(x, y)) }
func (a *alexArithmetic) sub(x, y *big.Int) *big.Int { return a.check(new(big.Int).Sub(x, y)) }
func (a *alexArithmetic) mul(x, y *big.Int) *big.Int { return a.check(new(big.Int).Mul(x, y)) }
func (a *alexArithmetic) div(x, y *big.Int) *big.Int {
	if y.Sign() == 0 || new(big.Int).Rem(x, y).Sign() != 0 {
		panic(alexFault{&NoValueError{"the determinant division is not exact"}})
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

// Knot labels follow one cyclic edge order; each under-out starts the next arc.
func alexArcs(pd *PdCode) [41]int {
	var starts [41]bool
	for x := range pd.CrossingCount() {
		r, _ := pd.Roles(x)
		starts[r.UnderOut] = true
	}
	var arcs [41]int
	arc := pd.CrossingCount() - 1
	for e := 1; e <= pd.EdgeCount(); e++ {
		if starts[e] {
			arc = (arc + 1) % pd.CrossingCount()
		}
		arcs[e] = arc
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
		for _, term := range [][2]int{{int(r.OverIn), 1 - t}, {int(r.UnderIn), underIn}, {int(r.UnderOut), underOut}} {
			c := arcs[term[0]]
			if c < n {
				m[x][c] = a.add(m[x][c], big.NewInt(int64(term[1])))
			}
		}
	}
	return alexDeterminant(a, m)
}

// AlexanderPolynomial returns the exact, unitless symmetric Delta(t), Delta(1)=1.
// InvalidInputError names pd for a link, then for more than 20 crossings.
// NoValueError reports 128-bit intermediate overflow, inexact division or failed normalization.
func AlexanderPolynomial(pd *PdCode) (LaurentPoly, error) {
	return alexTry(func() LaurentPoly { return alexander(pd) })
}

func alexander(pd *PdCode) LaurentPoly {
	if pd.ComponentCount() != 1 {
		panic(alexFault{&InvalidInputError{"pd", "the diagram must be a knot"}})
	}
	if pd.CrossingCount() > MaxAlexanderCrossings {
		panic(alexFault{&InvalidInputError{"pd", "too many crossings for the Alexander polynomial"}})
	}
	if pd.CrossingCount() == 0 {
		return LaurentPolyOne()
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
	return alexNormalize(a, c)
}

func alexNormalize(a *alexArithmetic, c [20]*big.Int) LaurentPoly {
	first := slices.IndexFunc(c[:], func(v *big.Int) bool { return v.Sign() != 0 })
	if first < 0 {
		panic(alexFault{polynomialOverflow()})
	}
	last := len(c) - 1
	for c[last].Sign() == 0 {
		last--
	}
	sum := big.NewInt(0)
	for _, v := range c {
		sum = a.add(sum, v)
	}
	if (sum.Cmp(big.NewInt(1)) != 0 && sum.Cmp(big.NewInt(-1)) != 0) || (last-first)%2 != 0 {
		panic(alexFault{&NoValueError{"the Alexander minor cannot be normalized"}})
	}
	var out [20]int64
	for j := first; j <= last; j++ {
		v := a.mul(c[j], sum)
		if !v.IsInt64() {
			panic(alexFault{polynomialOverflow()})
		}
		out[j-first] = v.Int64()
	}
	result := alexValue(LaurentPolyFromCoefficients(0, out[:]))
	high, _ := result.HighExponent()
	return alexValue(result.Shifted(-high / 2))
}

// ConwayPolynomial returns the exact, unitless nabla(z), Delta(t)=nabla(t^(1/2)-t^(-1/2)).
// Errors match AlexanderPolynomial; NoValueError also reports polynomial storage overflow.
func ConwayPolynomial(pd *PdCode) (LaurentPoly, error) {
	return alexTry(func() LaurentPoly {
		delta := alexander(pd)
		u := alexValue(LaurentPolyFromCoefficients(0, []int64{2, 0, 1}))
		previous, current := LaurentPolyMonomial(2, 0), u
		result := LaurentPolyMonomial(delta.Coefficient(0), 0)
		high, _ := delta.HighExponent()
		for k := int32(1); k <= high; k++ {
			result = alexValue(result.CheckedAdd(alexValue(current.CheckedScale(delta.Coefficient(k)))))
			next := alexValue(alexValue(u.CheckedMul(current)).CheckedSub(previous))
			previous, current = current, next
		}
		return result
	})
}

// KnotDeterminant returns the unitless exact |Delta(-1)| as uint64.
// Errors match AlexanderPolynomial; NoValueError also reports evaluation or uint64 overflow.
func KnotDeterminant(pd *PdCode) (uint64, error) {
	return alexTry(func() uint64 {
		value := alexValue(alexander(pd).Evaluate(-1))
		value = alexValue(checkedInt128(value.Abs(value)))
		if !value.IsUint64() {
			panic(alexFault{polynomialOverflow()})
		}
		return value.Uint64()
	})
}

// ArfInvariant returns the unitless Conway z^2 coefficient modulo two, in {0,1}.
// Errors match ConwayPolynomial, including InvalidInputError naming pd and NoValueError.
func ArfInvariant(pd *PdCode) (uint8, error) {
	return alexTry(func() uint8 {
		c := alexValue(ConwayPolynomial(pd)).Coefficient(2)
		return uint8((c%2 + 2) % 2)
	})
}
