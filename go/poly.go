package knots

import (
	"math"
	"math/big"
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

// LaurentPoly stores sum c_e*x^e with int64 coefficients and dimensionless int32
// exponents. The zero value is zero; checked operations return NoValueError on overflow.
type LaurentPoly struct {
	low    int32
	length int
	coeffs [LaurentTerms]int64
}

// LaurentPolyZero returns sum 0*x^e, with no bounds; no units or errors.
func LaurentPolyZero() LaurentPoly { return LaurentPoly{} }

// LaurentPolyOne returns 1*x^0; no units or errors.
func LaurentPolyOne() LaurentPoly { return LaurentPolyMonomial(1, 0) }

// LaurentPolyMonomial returns coefficient*x^exponent; exponents are dimensionless.
// A zero coefficient discards the exponent. No errors.
func LaurentPolyMonomial(coefficient int64, exponent int32) LaurentPoly {
	p := LaurentPolyZero()
	if coefficient != 0 {
		p.low, p.length, p.coeffs[0] = exponent, 1, coefficient
	}
	return p
}

// LaurentPolyFromCoefficients returns sum coefficients[i]*x^(low+i), trimming
// end zeros. Exponents are dimensionless; invalid spans or exponents return
// InvalidInputError naming coefficients, after trimming.
func LaurentPolyFromCoefficients(low int32, coefficients []int64) (LaurentPoly, error) {
	p, err := buildLaurent(int64(low), coefficients)
	if err != nil {
		return LaurentPoly{}, &InvalidInputError{"coefficients", "too many terms or an exponent above i32"}
	}
	return p, nil
}

// IsZero reports sum c_e*x^e == 0; no units or errors.
func (p LaurentPoly) IsZero() bool { return p.length == 0 }

// LowExponent returns min{e:c_e!=0}, dimensionless, and false for zero; no errors.
func (p LaurentPoly) LowExponent() (int32, bool) { return p.low, !p.IsZero() }

// HighExponent returns max{e:c_e!=0}, dimensionless, and false for zero; no errors.
func (p LaurentPoly) HighExponent() (int32, bool) {
	if p.IsZero() {
		return 0, false
	}
	high := int64(p.low) + int64(p.length) - 1
	if high < math.MinInt32 || high > math.MaxInt32 {
		return 0, false
	}
	return int32(high), true
}

// Coefficients returns a copy of c_low through c_high (empty for zero).
// Coefficient units follow the caller's variable convention; no errors.
func (p LaurentPoly) Coefficients() []int64 { return p.coeffs[:p.length] }

// Coefficient returns c_exponent, or zero outside the span; exponent is
// dimensionless and coefficient units follow the caller. No errors.
func (p LaurentPoly) Coefficient(exponent int32) int64 {
	i := int64(exponent) - int64(p.low)
	if i < 0 || i >= int64(p.length) {
		return 0
	}
	return p.coeffs[i]
}

// CheckedAdd returns p+other in the same variable and units; overflow or an
// unrepresentable exponent span returns NoValueError.
func (p LaurentPoly) CheckedAdd(other LaurentPoly) (LaurentPoly, error) {
	return combineLaurent(p, other, 1)
}

// CheckedSub returns p-other in the same variable and units; overflow (including
// negating MinInt64 before cancellation) or storage failure returns NoValueError.
func (p LaurentPoly) CheckedSub(other LaurentPoly) (LaurentPoly, error) {
	return combineLaurent(p, other, -1)
}

// CheckedScale returns c*p, with coefficient units multiplied by c's units;
// coefficient overflow returns NoValueError.
func (p LaurentPoly) CheckedScale(c int64) (LaurentPoly, error) {
	var out [LaurentTerms]int64
	for i, a := range p.coeffs[:p.length] {
		v, err := multiplyCoefficient(a, c)
		if err != nil {
			return LaurentPoly{}, err
		}
		out[i] = v
	}
	return buildLaurent(int64(p.low), out[:p.length])
}

// CheckedMul returns p*other by convolution in increasing index order. Exponents
// are dimensionless; coefficient overflow or storage failure returns NoValueError.
func (p LaurentPoly) CheckedMul(other LaurentPoly) (LaurentPoly, error) {
	if p.IsZero() || other.IsZero() {
		return LaurentPolyZero(), nil
	}
	var out [2 * LaurentTerms]int64
	for i, a := range p.coeffs[:p.length] {
		for j, b := range other.coeffs[:other.length] {
			v, err := multiplyCoefficient(a, b)
			if err != nil {
				return LaurentPoly{}, err
			}
			out[i+j], err = addCoefficient(out[i+j], v)
			if err != nil {
				return LaurentPoly{}, err
			}
		}
	}
	return buildLaurent(int64(p.low)+int64(other.low), out[:p.length+other.length-1])
}

// Shifted returns x^k*p, with dimensionless k; exponents outside int32 return
// NoValueError. Zero remains zero for every shift.
func (p LaurentPoly) Shifted(k int32) (LaurentPoly, error) {
	return buildLaurent(int64(p.low)+int64(k), p.coeffs[:p.length])
}

// Evaluate returns sum c_e*t^e as a fresh integer, checking signed 128-bit
// intermediates in Rust's Horner order. Units follow substitution for x.
// Negative powers require t=1 or -1 (InvalidInputError naming t); overflow
// returns NoValueError. The standard library big.Int represents the i128 result.
func (p LaurentPoly) Evaluate(t int64) (*big.Int, error) {
	if p.IsZero() {
		return new(big.Int), nil
	}
	if p.low < 0 && t != 1 && t != -1 {
		return nil, &InvalidInputError{"t", "a negative exponent needs t = 1 or t = -1"}
	}
	acc, x := new(big.Int), big.NewInt(t)
	for i := p.length - 1; i >= 0; i-- {
		acc.Mul(acc, x)
		if !fitsInt128(acc) {
			return nil, polynomialOverflow()
		}
		acc.Add(acc, big.NewInt(p.coeffs[i]))
		if !fitsInt128(acc) {
			return nil, polynomialOverflow()
		}
	}
	factor, err := evaluationFactor(t, p.low)
	if err != nil {
		return nil, err
	}
	acc.Mul(acc, factor)
	if !fitsInt128(acc) {
		return nil, polynomialOverflow()
	}
	return acc, nil
}

func evaluationFactor(t int64, low int32) (*big.Int, error) {
	n := int64(low)
	if n < 0 {
		n = -n
	}
	// These factors avoid billions of identity operations at extreme exponents.
	switch t {
	case 1:
		return big.NewInt(1), nil
	case -1:
		if n%2 != 0 {
			return big.NewInt(-1), nil
		}
		return big.NewInt(1), nil
	case 0:
		if n != 0 {
			return new(big.Int), nil
		}
	}
	factor, x := big.NewInt(1), big.NewInt(t)
	for ; n > 0; n-- {
		factor.Mul(factor, x)
		if !fitsInt128(factor) {
			return nil, polynomialOverflow()
		}
	}
	return factor, nil
}

func fitsInt128(v *big.Int) bool {
	if v.BitLen() < 128 {
		return true
	}
	// Only -2^127 fits when the magnitude needs 128 bits.
	if v.Sign() >= 0 || v.BitLen() != 128 {
		return false
	}
	var magnitude big.Int
	magnitude.Abs(v)
	return magnitude.TrailingZeroBits() == 127
}

func polynomialOverflow() error {
	return &NoValueError{"the result or an intermediate value does not fit the integer type"}
}

func polynomialTooLong() error {
	return &NoValueError{"the polynomial has more terms than LAURENT_TERMS"}
}

func addCoefficient(a, b int64) (int64, error) {
	if (b > 0 && a > math.MaxInt64-b) || (b < 0 && a < math.MinInt64-b) {
		return 0, polynomialOverflow()
	}
	return a + b, nil
}

func multiplyCoefficient(a, b int64) (int64, error) {
	if a == 0 || b == 0 {
		return 0, nil
	}
	if (a == math.MinInt64 && b == -1) || (b == math.MinInt64 && a == -1) {
		return 0, polynomialOverflow()
	}
	v := a * b
	if v/b != a {
		return 0, polynomialOverflow()
	}
	return v, nil
}

func buildLaurent(low int64, raw []int64) (LaurentPoly, error) {
	first, last := 0, len(raw)-1
	for first <= last && raw[first] == 0 {
		first++
	}
	if first > last {
		return LaurentPolyZero(), nil
	}
	for raw[last] == 0 {
		last--
	}
	if last-first+1 > LaurentTerms {
		return LaurentPoly{}, polynomialTooLong()
	}
	start, end := low+int64(first), low+int64(last)
	if start < math.MinInt32 || start > math.MaxInt32 || end < math.MinInt32 || end > math.MaxInt32 {
		return LaurentPoly{}, polynomialTooLong()
	}
	p := LaurentPoly{low: int32(start), length: last - first + 1}
	copy(p.coeffs[:], raw[first:last+1])
	return p, nil
}

func combineLaurent(a, b LaurentPoly, sign int64) (LaurentPoly, error) {
	if b.IsZero() {
		return a, nil
	}
	if a.IsZero() {
		return b.CheckedScale(sign)
	}
	low := int64(min(a.low, b.low))
	var out [2 * LaurentTerms]int64
	used := 0
	for n, p := range [2]LaurentPoly{a, b} {
		s := int64(1)
		if n == 1 {
			s = sign
		}
		offset := int64(p.low) - low
		for i, c := range p.coeffs[:p.length] {
			at := offset + int64(i)
			if at < 0 || at >= int64(len(out)) {
				return LaurentPoly{}, polynomialTooLong()
			}
			v, err := multiplyCoefficient(c, s)
			if err != nil {
				return LaurentPoly{}, err
			}
			out[at], err = addCoefficient(out[at], v)
			if err != nil {
				return LaurentPoly{}, err
			}
			used = max(used, int(at)+1)
		}
	}
	return buildLaurent(low, out[:used])
}

// Poly2 stores sum c_vz*v^v_exp*z^z_exp in a 64-by-32 fixed window.
// Exponents are dimensionless; checked coefficient/window failures return
// NoValueError. The zero value is the zero polynomial.
type Poly2 struct{ coeffs [64][32]int64 }

// Poly2Zero returns sum 0*v^i*z^j; no units or errors.
func Poly2Zero() Poly2 { return Poly2{} }

// Poly2One returns 1*v^0*z^0; no units or errors.
func Poly2One() Poly2 {
	p := Poly2Zero()
	p.coeffs[-Poly2VMin][-Poly2ZMin] = 1
	return p
}

func poly2Index(v, z int32) (int, int, bool) {
	if v < Poly2VMin || v > Poly2VMax || z < Poly2ZMin || z > Poly2ZMax {
		return 0, 0, false
	}
	return int(v - Poly2VMin), int(z - Poly2ZMin), true
}

// AddTerm adds coefficient*v^vExp*z^zExp in place. Exponents are dimensionless;
// zero is accepted before window checks. Window or coefficient overflow returns
// NoValueError and leaves p unchanged.
func (p *Poly2) AddTerm(coefficient int64, vExp, zExp int32) error {
	if coefficient == 0 {
		return nil
	}
	i, j, ok := poly2Index(vExp, zExp)
	if !ok {
		return &NoValueError{"an exponent is outside the window of Poly2"}
	}
	v, err := addCoefficient(p.coeffs[i][j], coefficient)
	if err != nil {
		return err
	}
	p.coeffs[i][j] = v
	return nil
}

// CheckedAdd returns p+other in the same variables and units, in row-major
// coefficient order; coefficient overflow returns NoValueError.
func (p Poly2) CheckedAdd(other Poly2) (Poly2, error) {
	out := p
	for i, row := range other.coeffs {
		for j, c := range row {
			v, err := addCoefficient(out.coeffs[i][j], c)
			if err != nil {
				return Poly2{}, err
			}
			out.coeffs[i][j] = v
		}
	}
	return out, nil
}

// Coefficient returns c_vExp,zExp, or zero outside the window. Exponents are
// dimensionless; coefficient units follow the caller. No errors.
func (p Poly2) Coefficient(vExp, zExp int32) int64 {
	i, j, ok := poly2Index(vExp, zExp)
	if !ok {
		return 0
	}
	return p.coeffs[i][j]
}

// IsZero reports sum c_ij*v^i*z^j == 0; no units or errors.
func (p Poly2) IsZero() bool {
	for _, row := range p.coeffs {
		for _, c := range row {
			if c != 0 {
				return false
			}
		}
	}
	return true
}

// VRange returns the smallest and largest used dimensionless v exponents, or
// false for zero; no errors.
func (p Poly2) VRange() (int32, int32, bool) { return p.exponentRange(true) }

// ZRange returns the smallest and largest used dimensionless z exponents, or
// false for zero; no errors.
func (p Poly2) ZRange() (int32, int32, bool) { return p.exponentRange(false) }

func (p Poly2) exponentRange(vAxis bool) (int32, int32, bool) {
	low, high, used := int32(0), int32(0), false
	for i, row := range p.coeffs {
		for j, c := range row {
			if c == 0 {
				continue
			}
			e := int32(j) + Poly2ZMin
			if vAxis {
				e = int32(i) + Poly2VMin
			}
			if !used {
				low, high, used = e, e, true
			}
			low, high = min(low, e), max(high, e)
		}
	}
	return low, high, used
}
