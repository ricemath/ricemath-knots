package knots

import (
	"errors"
	"math"
	"math/big"
	"slices"
	"strings"
	"testing"
)

func lp(t *testing.T, low int32, coefficients []int64) LaurentPoly {
	t.Helper()
	p, err := LaurentPolyFromCoefficients(low, coefficients)
	require(t, err == nil, err)
	return p
}

// Given canonical polynomials, when arithmetic runs, then exact Rust results hold.
func TestLaurentPolyArithmetic(t *testing.T) {
	a, b := lp(t, -1, []int64{1, -1, 1}), lp(t, 0, []int64{0, 2})
	for _, tc := range []struct {
		name string
		run  func() (LaurentPoly, error)
		want LaurentPoly
	}{
		{"add", func() (LaurentPoly, error) { return a.CheckedAdd(b) }, lp(t, -1, []int64{1, -1, 3})},
		{"sub", func() (LaurentPoly, error) { return a.CheckedSub(a) }, LaurentPolyZero()},
		{"mul", func() (LaurentPoly, error) { return a.CheckedMul(b) }, lp(t, 0, []int64{2, -2, 2})},
		{"scale", func() (LaurentPoly, error) { return a.CheckedScale(-3) }, lp(t, -1, []int64{-3, 3, -3})},
		{"shift", func() (LaurentPoly, error) { return a.Shifted(2) }, lp(t, 1, []int64{1, -1, 1})},
	} {
		t.Run(tc.name, func(t *testing.T) { got, err := tc.run(); require(t, err == nil && got == tc.want, err) })
	}
	lo, ok := a.LowExponent()
	require(t, ok && lo == -1, lo)
	hi, ok := a.HighExponent()
	require(t, ok && hi == 1, hi)
	require(t, a.Coefficient(0) == -1 && a.Coefficient(7) == 0, a)
	for _, tc := range []struct {
		p       LaurentPoly
		x, want int64
	}{{a, -1, -3}, {b, 3, 6}, {LaurentPolyZero(), 0, 0}} {
		got, err := tc.p.Evaluate(tc.x)
		require(t, err == nil && got.Cmp(big.NewInt(tc.want)) == 0, err)
	}
	_, err := a.Evaluate(2)
	checkInput(t, err, "t")
	require(t, lp(t, 3, []int64{0, 0, 5, 0}) == LaurentPolyMonomial(5, 5), "trim")
	require(t, LaurentPolyMonomial(0, 9).IsZero(), "zero monomial")
	require(t, slices.Equal(LaurentPolyOne().Coefficients(), []int64{1}), "one")
	require(t, (LaurentPoly{}) == LaurentPolyZero(), "default")
	c := a.Coefficients()
	c[0] = 99
	require(t, a.Coefficient(-1) == 1, "coefficient alias")
}

// Given storage or arithmetic limits, when exceeded, then named errors replace wrapped values.
func TestLaurentPolyLimits(t *testing.T) {
	bigPoly := LaurentPolyMonomial(math.MaxInt64, 0)
	half := lp(t, 0, slices.Repeat([]int64{1}, 100))
	minPoly := LaurentPolyMonomial(math.MinInt64, 0)
	for _, run := range []func() (LaurentPoly, error){
		func() (LaurentPoly, error) { return bigPoly.CheckedAdd(bigPoly) },
		func() (LaurentPoly, error) { return half.CheckedMul(half) },
		func() (LaurentPoly, error) { return LaurentPolyOne().CheckedAdd(LaurentPolyMonomial(1, 200)) },
		func() (LaurentPoly, error) { return LaurentPolyOne().CheckedAdd(LaurentPolyMonomial(1, 300)) },
		func() (LaurentPoly, error) { return LaurentPolyMonomial(1, math.MaxInt32).Shifted(1) },
		func() (LaurentPoly, error) { return LaurentPolyMonomial(1, math.MinInt32).Shifted(-1) },
		func() (LaurentPoly, error) { return minPoly.CheckedScale(-1) },
		func() (LaurentPoly, error) { return minPoly.CheckedSub(minPoly) },
		func() (LaurentPoly, error) { return bigPoly.CheckedMul(LaurentPolyMonomial(2, 0)) },
	} {
		_, err := run()
		require(t, errors.Is(err, ErrNoValue), err)
	}
	for _, tc := range []struct {
		low int32
		c   []int64
	}{
		{0, slices.Repeat([]int64{1}, 129)}, {math.MaxInt32, []int64{1, 1}}, {math.MaxInt32, []int64{0, 1}},
	} {
		_, err := LaurentPolyFromCoefficients(tc.low, tc.c)
		checkInput(t, err, "coefficients")
	}
	require(t, lp(t, math.MaxInt32, []int64{0, 0}).IsZero(), "zero before exponent check")
	trimmed := append(make([]int64, 129), 1)
	require(t, lp(t, 0, trimmed) == LaurentPolyMonomial(1, 129), "trim before span check")
	zero := LaurentPolyZero()
	_, ok := zero.LowExponent()
	require(t, !ok, "zero low")
	_, ok = zero.HighExponent()
	require(t, !ok && len(zero.Coefficients()) == 0, "zero high")
	for _, x := range []int64{0, 2, -2} {
		_, err := LaurentPolyMonomial(1, -1).Evaluate(x)
		checkInput(t, err, "t")
	}
	_, err := LaurentPolyMonomial(1, 2).Evaluate(math.MaxInt64)
	require(t, err == nil, err)
	_, err = LaurentPolyMonomial(1, 3).Evaluate(math.MaxInt64)
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = lp(t, 0, []int64{1, 0, 0, 1}).Evaluate(math.MaxInt64)
	require(t, errors.Is(err, ErrNoValue), err)
}

// Given a fixed two-variable window, when terms change, then bounds and errors match Rust.
func TestPoly2(t *testing.T) {
	p := Poly2Zero()
	require(t, p.IsZero() && p == (Poly2{}), "zero")
	_, _, ok := p.VRange()
	require(t, !ok, "empty v")
	_, _, ok = p.ZRange()
	require(t, !ok, "empty z")
	require(t, p.AddTerm(2, 3, -1) == nil && p.AddTerm(-1, -2, 4) == nil, "terms")
	require(t, p.Coefficient(3, -1) == 2, "coefficient")
	lo, hi, ok := p.VRange()
	require(t, ok && lo == -2 && hi == 3, "v range")
	lo, hi, ok = p.ZRange()
	require(t, ok && lo == -1 && hi == 4, "z range")
	q, err := p.CheckedAdd(Poly2One())
	require(t, err == nil && q.Coefficient(0, 0) == 1 && p.Coefficient(0, 0) == 0, err)
	for _, exps := range [][2]int32{{32, 0}, {-33, 0}, {0, -13}, {0, 20}, {math.MinInt32, math.MaxInt32}} {
		before := p
		err := p.AddTerm(1, exps[0], exps[1])
		require(t, errors.Is(err, ErrNoValue) && p == before, err)
		require(t, p.AddTerm(0, exps[0], exps[1]) == nil && p.Coefficient(exps[0], exps[1]) == 0, "zero outside window")
	}
	before := p
	err = p.AddTerm(math.MaxInt64, 3, -1)
	require(t, errors.Is(err, ErrNoValue) && p == before, err)
	require(t, p.AddTerm(-2, 3, -1) == nil && p.AddTerm(1, -2, 4) == nil && p.IsZero(), "cancel")
	require(t, p.AddTerm(math.MaxInt64, -32, -12) == nil && p.AddTerm(1, 31, 19) == nil, "edges")
	_, err = p.CheckedAdd(p)
	require(t, errors.Is(err, ErrNoValue), err)
	lo, hi, ok = p.VRange()
	require(t, ok && lo == -32 && hi == 31, "v edges")
	lo, hi, ok = p.ZRange()
	require(t, ok && lo == -12 && hi == 19, "z edges")
}

// Given generated polynomial outputs, when rebuilt, then canonical coefficients replay exactly.
func TestLaurentPolyReplay(t *testing.T) {
	count := 0
	replay(t, func(r []string) {
		if r[5] != "-" || !slices.Contains([]string{"kauffman_bracket", "jones_polynomial", "alexander_polynomial", "conway_polynomial"}, r[0]) {
			return
		}
		for _, text := range r[6:8] {
			if text == "-" {
				continue
			}
			c := parse[[]int64](t, "["+strings.ReplaceAll(text, ";", ",")+"]")
			require(t, c[0] >= math.MinInt32 && c[0] <= math.MaxInt32, r[1])
			p := lp(t, fixtureExponent(t, c[0]), c[1:])
			require(t, slices.Equal(p.Coefficients(), c[1:]), r[1])
			for i, want := range c[1:] {
				require(t, p.Coefficient(fixtureExponent(t, c[0]+int64(i))) == want, r[1])
			}
			count++
		}
	})
	require(t, count > 0, "no polynomial outputs")
	t.Logf("LaurentPoly output replay: %d values", count)
}

func TestPoly2Replay(t *testing.T) {
	count := 0
	replay(t, func(r []string) {
		if r[0] != "homfly_polynomial" || r[5] != "-" {
			return
		}
		c := parse[[]int64](t, "["+strings.ReplaceAll(r[6], ";", ",")+"]")
		require(t, len(c) >= 4 && c[2] >= 0 && c[2] <= 64 && c[3] >= 0 && c[3] <= 32 && len(c) == 4+int(c[2]*c[3]), r[1])
		p := Poly2Zero()
		for i := int64(0); i < c[2]; i++ {
			for j := int64(0); j < c[3]; j++ {
				err := p.AddTerm(c[4+i*c[3]+j], fixtureExponent(t, c[0]+i), fixtureExponent(t, c[1]+j))
				require(t, err == nil, err)
			}
		}
		for i := int64(0); i < c[2]; i++ {
			for j := int64(0); j < c[3]; j++ {
				require(t, p.Coefficient(fixtureExponent(t, c[0]+i), fixtureExponent(t, c[1]+j)) == c[4+i*c[3]+j], r[1])
			}
		}
		count++
	})
	require(t, count > 0, "no Poly2 outputs")
	t.Logf("Poly2 output replay: %d values", count)
}

// Given signed-128 boundaries, when evaluating, then every intermediate stays in range.
func TestLaurentPolyEvaluation128(t *testing.T) {
	limit := new(big.Int).Lsh(big.NewInt(1), 127)
	negativeLimit := new(big.Int).Neg(limit)
	p := LaurentPolyMonomial(-2, 126)
	got, err := p.Evaluate(2)
	require(t, err == nil && got.Cmp(negativeLimit) == 0, err)
	_, err = LaurentPolyMonomial(2, 126).Evaluate(2)
	require(t, errors.Is(err, ErrNoValue), err)
	for _, tc := range []struct {
		c        int64
		exponent int32
		x        int64
	}{
		{1, 127, -2}, {math.MinInt64, 64, 2},
	} {
		got, err := LaurentPolyMonomial(tc.c, tc.exponent).Evaluate(tc.x)
		require(t, err == nil && got.Cmp(negativeLimit) == 0, err)
	}
	// Horner's multiply overflows before the following -1 could bring it back in range.
	c := make([]int64, 128)
	c[0], c[127] = -1, 1
	_, err = lp(t, 0, c).Evaluate(2)
	require(t, errors.Is(err, ErrNoValue), err)
	c[0], c[127] = -1, -1
	_, err = lp(t, 0, c).Evaluate(2)
	require(t, errors.Is(err, ErrNoValue), err)
	for _, exponent := range []int32{math.MinInt32, math.MaxInt32} {
		p := LaurentPolyMonomial(3, exponent)
		got, err := p.Evaluate(1)
		require(t, err == nil && got.Int64() == 3, err)
		got, err = p.Evaluate(-1)
		want := int64(3)
		if exponent%2 != 0 {
			want = -3
		}
		require(t, err == nil && got.Int64() == want, err)
	}
}

func fixtureExponent(t *testing.T, n int64) int32 {
	t.Helper()
	if n < math.MinInt32 || n > math.MaxInt32 {
		t.Fatalf("fixture exponent outside int32: %d", n)
		return 0
	}
	return int32(n)
}
