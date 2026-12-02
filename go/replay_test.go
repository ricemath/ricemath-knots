package knots

import (
	"errors"
	"fmt"
	"math/big"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

// replayRow keeps raw arguments so refused constructors retain their named errors.
type replayRow struct{ pdText, braidText, ints, oracle, x string }

func (r *replayRow) PD() (PdCode, error) {
	c, err := crossings(r.pdText)
	if err != nil {
		return PdCode{}, err
	}
	return NewPdCode(c)
}
func (r *replayRow) Braid(k int) (BraidWord, error) {
	parts := strings.Split(r.braidText, "|")
	if k < 0 || k >= len(parts) {
		return BraidWord{}, fmt.Errorf("no braid %d", k)
	}
	n, letters, ok := strings.Cut(parts[k], ":")
	if !ok {
		return BraidWord{}, fmt.Errorf("bad braid %q", parts[k])
	}
	strands, err := strconv.Atoi(n)
	if err != nil {
		return BraidWord{}, err
	}
	word := make([]int8, 0, 64)
	for _, s := range strings.Split(letters, ",") {
		if s == "" {
			continue
		}
		v, e := strconv.ParseInt(s, 10, 8)
		if e != nil {
			return BraidWord{}, e
		}
		word = append(word, int8(v))
	}
	return NewBraidWord(strands, word)
}
func (r *replayRow) Ints() ([]*big.Int, error) { return exact(r.ints) }

// crossings parses four uint8 labels per crossing; '-' means the unknot.
func crossings(field string) ([][4]uint8, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, ";")
	out := make([][4]uint8, len(parts))
	for i, c := range parts {
		labels := strings.Split(c, ",")
		if len(labels) != 4 {
			return nil, fmt.Errorf("bad crossing %q", c)
		}
		for j, s := range labels {
			v, err := strconv.ParseUint(s, 10, 8)
			if err != nil {
				return nil, err
			}
			out[i][j] = uint8(v)
		}
	}
	return out, nil
}

// exact parses signed 128-bit integers; '-' means no values. No tolerance applies.
func exact(field string) ([]*big.Int, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, ";")
	out := make([]*big.Int, len(parts))
	for i, s := range parts {
		v, ok := new(big.Int).SetString(s, 10)
		if !ok {
			return nil, fmt.Errorf("bad integer %q", s)
		}
		if _, err := checkedInt128(v); err != nil {
			return nil, err
		}
		out[i] = v
	}
	return out, nil
}

// laurent emits the lowest exponent followed by coefficients; zero is empty.
func laurent(p LaurentPoly) []string {
	low, ok := p.LowExponent()
	if !ok {
		return nil
	}
	v := one(low)
	for _, c := range p.Coefficients() {
		v = append(v, strconv.FormatInt(c, 10))
	}
	return v
}

// poly2 emits vlo,zlo,vn,zn followed by coefficients, with v outermost.
func poly2(p Poly2) []string {
	vlo, vhi, vok := p.VRange()
	zlo, zhi, zok := p.ZRange()
	if !vok || !zok {
		return nil
	}
	v := []string{one(vlo)[0], one(zlo)[0], one(vhi - vlo + 1)[0], one(zhi - zlo + 1)[0]}
	for a := vlo; a <= vhi; a++ {
		for b := zlo; b <= zhi; b++ {
			v = append(v, one(p.Coefficient(a, b))[0])
		}
	}
	return v
}

// pd emits n followed by a,b,c,d,sign per crossing.
func pd(p PdCode) []string {
	v := one(p.CrossingCount())
	for x, c := range p.Crossings() {
		for _, e := range c {
			v = append(v, one(e)[0])
		}
		s, _ := p.Sign(x)
		v = append(v, one(s)[0])
	}
	return v
}

// braid emits strands followed by signed letters.
func braid(b BraidWord) []string {
	v := one(b.Strands())
	for _, l := range b.Letters() {
		v = append(v, one(l)[0])
	}
	return v
}
func one[V ~int | ~int8 | ~int32 | ~int64 | ~uint8 | ~uint32 | ~uint64](v V) []string {
	return []string{fmt.Sprint(v)}
}
func flag(b bool) []string {
	if b {
		return one(1)
	}
	return one(0)
}
func order(o int) []string {
	if o < 0 {
		return one(-1)
	}
	if o > 0 {
		return one(1)
	}
	return one(0)
}

// replayPD and replayBraid pass constructor failures through before invoking a function.
func replayPD[V any](r *replayRow, f func(*PdCode) (V, error), encode func(V) []string) ([]string, error) {
	p, err := r.PD()
	if err != nil {
		return nil, err
	}
	v, err := f(&p)
	if err != nil {
		return nil, err
	}
	return encode(v), nil
}
func replayBraid[V any](r *replayRow, f func(*BraidWord) (V, error), encode func(V) []string) ([]string, error) {
	b, err := r.Braid(0)
	if err != nil {
		return nil, err
	}
	v, err := f(&b)
	if err != nil {
		return nil, err
	}
	return encode(v), nil
}

type replayTesting interface {
	Helper()
	Errorf(string, ...any)
	Logf(string, ...any)
}
type replayReport struct {
	Rows, ErrorRows, XRows int
	WorstError             big.Int
}

func finish(t replayTesting, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
}
func errorOK(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(err, &e) && e.Name == name
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

// compareExact checks length and every integer, recording maximum absolute error.
func compareExact(got []string, want string, worst *big.Int) bool {
	expected, err := exact(want)
	if err != nil {
		return false
	}
	equal := len(got) == len(expected)
	for i, s := range got {
		v, ok := new(big.Int).SetString(s, 10)
		if !ok {
			return false
		}
		if i >= len(expected) {
			continue
		}
		diff := new(big.Int).Sub(v, expected[i])
		diff.Abs(diff)
		if diff.Sign() != 0 {
			equal = false
		}
		if diff.Cmp(worst) > 0 {
			worst.Set(diff)
		}
	}
	return equal
}

// replayExact checks every O value and present X value with exact equality, collecting all failures.
// A function with no rows fails. One Errorf begins with "failed rows"; each report is logged.
func replayExact(t replayTesting, function string, f func(*replayRow) ([]string, error)) replayReport {
	t.Helper()
	var report replayReport
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	if err != nil {
		finish(t, []string{err.Error()})
		return report
	}
	var failures []string
	for _, row := range table.Rows {
		if row[table.Col("function")] != function {
			continue
		}
		report.Rows++
		r := &replayRow{row[table.Col("pd")], row[table.Col("braid")], row[table.Col("ints")], row[table.Col("o")], row[table.Col("x")]}
		got, e := f(r)
		at := fmt.Sprintf("exact.tsv %s case=%s ints=%s", function, row[table.Col("case")], r.ints)
		wantError := row[table.Col("error")]
		if wantError != "-" {
			report.ErrorRows++
			if !errorOK(wantError, e) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, wantError, e))
			}
			continue
		}
		if e != nil {
			failures = append(failures, fmt.Sprintf("%s: expected value, got %v", at, e))
			continue
		}
		if !compareExact(got, r.oracle, &report.WorstError) {
			failures = append(failures, fmt.Sprintf("%s: route O: got %v, oracle %s", at, got, r.oracle))
		}
		if r.x != "-" {
			report.XRows++
			if !compareExact(got, r.x, &report.WorstError) {
				failures = append(failures, fmt.Sprintf("%s: route X: got %v, x %s", at, got, r.x))
			}
		}
	}
	if report.Rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	finish(t, failures)
	t.Logf("exact.tsv %s: %+v", function, report)
	return report
}

type replayCapture struct{ messages []string }

func (*replayCapture) Helper() {}
func (c *replayCapture) Errorf(f string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, args...))
}
func (*replayCapture) Logf(string, ...any) {}

// Given wrong values, when replay runs, then all failures appear in one message; missing rows also fail.
func TestReplayGuard(t *testing.T) {
	for _, function := range []string{"alexander_polynomial", "absent"} {
		c := &replayCapture{}
		replayExact(c, function, func(r *replayRow) ([]string, error) {
			return replayPD(r, func(p *PdCode) (LaurentPoly, error) {
				v, e := AlexanderPolynomial(p)
				if e != nil {
					return v, e
				}
				return v.CheckedScale(2)
			}, laurent)
		})
		require(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows"), c.messages)
	}
	require(t, !compareExact([]string{"1.000001"}, "1", new(big.Int)), "fractional perturbation accepted")
}

// Given shared encodings, when helpers run, then canonical zero, signs and argument forms agree.
func TestReplayHelpers(t *testing.T) {
	require(t, len(laurent(LaurentPolyZero())) == 0 && len(poly2(Poly2Zero())) == 0, "zero")
	require(t, slices.Equal(poly2(Poly2One()), []string{"0", "0", "1", "1", "1"}), "poly2")
	require(t, slices.Equal(flag(true), one(1)) && slices.Equal(order(-7), one(-1)), "flags")
	r := &replayRow{pdText: "-", braidText: "2:1,-1|3:", ints: "0;1"}
	b, err := r.Braid(0)
	require(t, err == nil && slices.Equal(braid(b), []string{"2", "1", "-1"}), err)
	b, err = r.Braid(1)
	require(t, err == nil && b.IsEmpty(), err)
	ints, err := r.Ints()
	require(t, err == nil && len(ints) == 2 && ints[1].Int64() == 1, err)
}
