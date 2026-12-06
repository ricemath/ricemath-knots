package knots

import (
	"math"
	"math/big"
	"slices"
)

// LaurentTerms is the maximum unitless exponent span of a LaurentPoly.
const LaurentTerms = 128

const (
	// Poly2VMin is the smallest dimensionless v exponent in Poly2.
	Poly2VMin int32 = -32
	// Poly2VMax is the largest dimensionless v exponent in Poly2.
	Poly2VMax int32 = 31
	// Poly2ZMin is the smallest dimensionless z exponent in Poly2.
	Poly2ZMin int32 = -12
	// Poly2ZMax is the largest dimensionless z exponent in Poly2.
	Poly2ZMax int32 = 19
)

// LaurentPoly stores sum c_e*x^e, dimensionless powers, int64 coefficients; overflow returns NoValueError.
type LaurentPoly struct {
	low    int32
	length int
	coeffs [LaurentTerms]int64
}

// LaurentPolyZero returns sum 0*x^e, with no bounds; no units or errors.
func LaurentPolyZero() LaurentPoly { return LaurentPoly{} }

// LaurentPolyOne returns 1*x^0; no units or errors.
func LaurentPolyOne() LaurentPoly { return LaurentPolyMonomial(1, 0) }

// LaurentPolyMonomial returns coefficient*x^exponent (dimensionless); zero discards exponent. No errors.
func LaurentPolyMonomial(coefficient int64, exponent int32) LaurentPoly {
	p := LaurentPolyZero()
	if coefficient != 0 {
		p.low, p.length, p.coeffs[0] = exponent, 1, coefficient
	}
	return p
}

// LaurentPolyFromCoefficients trims sum coefficients[i]*x^(low+i), dimensionless; invalid bounds return InvalidInputError (coefficients).
func LaurentPolyFromCoefficients(low int32, coefficients []int64) (LaurentPoly, error) {
	p, err := buildLaurent(int64(low), coefficients)
	if err != nil {
		return LaurentPoly{}, &InvalidInputError{"coefficients", "too many terms or an exponent above i32"}
	}
	return p, nil
}

// IsZero reports sum c_e*x^e == 0; no units or errors.
func (p *LaurentPoly) IsZero() bool { return p.length == 0 }

// LowExponent returns min{e:c_e!=0}, dimensionless, and false for zero; no errors.
func (p *LaurentPoly) LowExponent() (int32, bool) { return p.low, !p.IsZero() }

// HighExponent returns max{e:c_e!=0}, dimensionless, and false for zero; no errors.
func (p *LaurentPoly) HighExponent() (int32, bool) {
	high := int64(p.low) + int64(p.length) - 1
	if p.IsZero() || high < math.MinInt32 || high > math.MaxInt32 {
		return 0, false
	}
	return int32(high), true
}

// Coefficients returns copied c_low through c_high in caller units; empty for zero, no errors.
func (p *LaurentPoly) Coefficients() []int64 {
	coeffs := p.coeffs
	return coeffs[:p.length]
}

// Coefficient returns c_exponent in caller units, zero outside the dimensionless span; no errors.
func (p *LaurentPoly) Coefficient(exponent int32) int64 {
	i := int64(exponent) - int64(p.low)
	if i < 0 || i >= int64(p.length) {
		return 0
	}
	return p.coeffs[i]
}

// CheckedAdd returns p+other in caller units; overflow or excessive span returns NoValueError.
func (p *LaurentPoly) CheckedAdd(other *LaurentPoly) (LaurentPoly, error) {
	return combineLaurent(p, other, 1)
}

// CheckedSub returns p-other in caller units; NoValueError includes negation before cancellation.
func (p *LaurentPoly) CheckedSub(other *LaurentPoly) (LaurentPoly, error) {
	return combineLaurent(p, other, -1)
}

// CheckedScale returns c*p with multiplied coefficient units; overflow returns NoValueError.
func (p *LaurentPoly) CheckedScale(c int64) (LaurentPoly, error) {
	mono := LaurentPolyMonomial(c, 0)
	return p.CheckedMul(&mono)
}

// CheckedMul returns p*other in multiplied units, increasing-index convolution; overflow returns NoValueError.
func (p *LaurentPoly) CheckedMul(other *LaurentPoly) (LaurentPoly, error) {
	if p.IsZero() || other.IsZero() {
		return LaurentPolyZero(), nil
	}
	var out [2 * LaurentTerms]int64
	for i, a := range p.coeffs[:p.length] {
		for j, b := range other.coeffs[:other.length] {
			if err := accumulateCoefficient(&out[i+j], a, b); err != nil {
				return LaurentPoly{}, err
			}
		}
	}
	return buildLaurent(int64(p.low)+int64(other.low), out[:p.length+other.length-1])
}

// Shifted returns x^k*p, dimensionless k; NoValueError for exponents outside int32. Zero stays zero.
func (p *LaurentPoly) Shifted(k int32) (LaurentPoly, error) {
	return buildLaurent(int64(p.low)+int64(k), p.coeffs[:p.length])
}

// Evaluate returns sum c_e*t^e as big.Int with substitution units and checked i128 Horner steps.
// Negative powers require t=1 or -1 (InvalidInputError naming t); overflow returns NoValueError.
func (p *LaurentPoly) Evaluate(t int64) (*big.Int, error) {
	if p.IsZero() {
		return new(big.Int), nil
	}
	if p.low < 0 && t != 1 && t != -1 {
		return nil, &InvalidInputError{"t", "a negative exponent needs t = 1 or t = -1"}
	}
	acc, x := new(big.Int), big.NewInt(t)
	for i := p.length - 1; i >= 0; i-- {
		acc.Mul(acc, x)
		if _, err := checkedInt128(acc); err != nil {
			return nil, err
		}
		acc.Add(acc, big.NewInt(p.coeffs[i]))
		if _, err := checkedInt128(acc); err != nil {
			return nil, err
		}
	}
	factor, err := evaluationFactor(t, p.low)
	if err != nil {
		return nil, err
	}
	return checkedInt128(acc.Mul(acc, factor))
}

func evaluationFactor(t int64, low int32) (*big.Int, error) {
	n := max(int64(low), -int64(low))
	if t == -1 {
		return big.NewInt(1 - 2*(n%2)), nil
	}
	if n > 0 && (t == 0 || t == 1) {
		return big.NewInt(t), nil
	}
	// For |t| >= 2, magnitudes grow monotonically; powers beyond 127 cannot fit.
	if n > 127 {
		return nil, polynomialOverflow()
	}
	return checkedInt128(new(big.Int).Exp(big.NewInt(t), big.NewInt(n), nil))
}

func checkedInt128(v *big.Int) (*big.Int, error) {
	if v.BitLen() > 127 && (v.Sign() >= 0 || v.BitLen() != 128 || v.TrailingZeroBits() != 127) {
		return nil, polynomialOverflow()
	}
	return v, nil
}

func polynomialOverflow() error {
	return &NoValueError{"the result or an intermediate value does not fit the integer type"}
}

func polynomialTooLong() error {
	return &NoValueError{"the polynomial has more terms than LAURENT_TERMS"}
}

func accumulateCoefficient(sum *int64, a, b int64) error {
	product := a * b
	if (b != 0 && product/b != a) || (a == math.MinInt64 && b == -1) {
		return polynomialOverflow()
	}
	if (product > 0 && *sum > math.MaxInt64-product) || (product < 0 && *sum < math.MinInt64-product) {
		return polynomialOverflow()
	}
	*sum += product
	return nil
}

func buildLaurent(low int64, raw []int64) (LaurentPoly, error) {
	first, last := slices.IndexFunc(raw, func(c int64) bool { return c != 0 }), len(raw)-1
	if first < 0 {
		return LaurentPolyZero(), nil
	}
	for raw[last] == 0 {
		last--
	}
	start, end := low+int64(first), low+int64(last)
	if last-first+1 > LaurentTerms || start < math.MinInt32 || start > math.MaxInt32 || end < math.MinInt32 || end > math.MaxInt32 {
		return LaurentPoly{}, polynomialTooLong()
	}
	p := LaurentPoly{low: int32(start), length: last - first + 1}
	copy(p.coeffs[:], raw[first:last+1])
	return p, nil
}

func combineLaurent(a, b *LaurentPoly, sign int64) (LaurentPoly, error) {
	if b.IsZero() {
		return *a, nil
	}
	if a.IsZero() {
		return b.CheckedScale(sign)
	}
	low := int64(min(a.low, b.low))
	var out [2 * LaurentTerms]int64
	used := 0
	for n, p := range [2]*LaurentPoly{a, b} {
		s := [2]int64{1, sign}[n]
		offset := int64(p.low) - low
		for i, c := range p.coeffs[:p.length] {
			at := offset + int64(i)
			if at < 0 || at >= int64(len(out)) {
				return LaurentPoly{}, polynomialTooLong()
			}
			if err := accumulateCoefficient(&out[at], c, s); err != nil {
				return LaurentPoly{}, err
			}
			used = max(used, int(at)+1)
		}
	}
	return buildLaurent(low, out[:used])
}

// Poly2 stores sum c_vz*v^v_exp*z^z_exp in dimensionless 64-by-32 powers; overflow returns NoValueError.
type Poly2 struct{ coeffs [64 * 32]int64 }

// Poly2Zero returns sum 0*v^i*z^j; no units or errors.
func Poly2Zero() Poly2 { return Poly2{} }

// Poly2One returns 1*v^0*z^0; no units or errors.
func Poly2One() Poly2 {
	return Poly2{coeffs: [64 * 32]int64{-Poly2VMin*32 - Poly2ZMin: 1}}
}

func poly2Index(v, z int32) (int, bool) {
	if v < Poly2VMin || v > Poly2VMax || z < Poly2ZMin || z > Poly2ZMax {
		return 0, false
	}
	return int(v-Poly2VMin)*32 + int(z-Poly2ZMin), true
}

// AddTerm adds coefficient*v^vExp*z^zExp with dimensionless exponents; zero bypasses bounds.
// Window or coefficient overflow returns NoValueError and leaves p unchanged.
func (p *Poly2) AddTerm(coefficient int64, vExp, zExp int32) error {
	if coefficient == 0 {
		return nil
	}
	i, ok := poly2Index(vExp, zExp)
	if !ok {
		return &NoValueError{"an exponent is outside the window of Poly2"}
	}
	return accumulateCoefficient(&p.coeffs[i], coefficient, 1)
}

// CheckedAdd returns p+other in caller units and row-major order; overflow returns NoValueError.
func (p *Poly2) CheckedAdd(other *Poly2) (Poly2, error) {
	out := *p
	for i, c := range &other.coeffs {
		if err := accumulateCoefficient(&out.coeffs[i], c, 1); err != nil {
			return Poly2{}, err
		}
	}
	return out, nil
}

// Coefficient returns c_vExp,zExp in caller units, zero outside dimensionless window; no errors.
func (p *Poly2) Coefficient(vExp, zExp int32) int64 {
	i, ok := poly2Index(vExp, zExp)
	if !ok {
		return 0
	}
	return p.coeffs[i]
}

// IsZero reports sum c_ij*v^i*z^j == 0; no units or errors.
func (p *Poly2) IsZero() bool { return *p == (Poly2{}) }

// VRange returns min/max dimensionless v powers, false for zero; no errors.
func (p *Poly2) VRange() (low, high int32, ok bool) {
	low, high, ok = p.exponentRange(true)
	return low, high, ok
}

// ZRange returns min/max dimensionless z powers, false for zero; no errors.
func (p *Poly2) ZRange() (low, high int32, ok bool) {
	low, high, ok = p.exponentRange(false)
	return low, high, ok
}

func (p *Poly2) exponentRange(vAxis bool) (low, high int32, ok bool) {
	low, high = 64, -33
	for i, c := range &p.coeffs {
		if c == 0 {
			continue
		}
		e := int32(i%32) + Poly2ZMin
		if vAxis {
			e = int32(i/32) + Poly2VMin
		}
		low, high = min(low, e), max(high, e)
	}
	ok = high >= low
	return low, high, ok
}
