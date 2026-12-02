package knots

import (
	"errors"
	"fmt"
	"math/big"
	"strings"
	"testing"
)

// replayRow keeps fixture text so constructor errors retain their names.
type replayRow struct {
	t                                  *testing.T
	pdText, braidText, ints, oracle, x string
}

func crossings(t *testing.T, field string) [][4]uint8 {
	if field == "-" {
		return nil
	}
	raw := parse[[][]uint8](t, "[["+strings.ReplaceAll(field, ";", "],[")+"]]")
	out := make([][4]uint8, len(raw))
	for i, c := range raw {
		require(t, len(c) == 4, "a crossing needs four labels")
		out[i] = [4]uint8(c)
	}
	return out
}

func exact(t *testing.T, field string) []*big.Int {
	if field == "-" {
		return nil
	}
	values := parse[[]*big.Int](t, "["+strings.ReplaceAll(field, ";", ",")+"]")
	for _, v := range values {
		_, err := checkedInt128(v)
		require(t, err == nil, err)
	}
	return values
}
func (r *replayRow) PD() (PdCode, error) { return NewPdCode(crossings(r.t, r.pdText)) }
func (r *replayRow) Ints() []*big.Int    { return exact(r.t, r.ints) }
func (r *replayRow) Braid(k int) (BraidWord, error) {
	parts := strings.Split(strings.Split(r.braidText, "|")[k], ":")
	return NewBraidWord(parse[int](r.t, parts[0]), parse[[]int8](r.t, "["+parts[1]+"]"))
}

// vectors flattens exact integer scalars and slices without a tolerance.
func vectors(v ...any) []string {
	return strings.Fields(strings.NewReplacer("[", " ", "]", " ").Replace(fmt.Sprint(v...)))
}

// laurent emits low, then coefficients; zero is empty.
func laurent(p LaurentPoly) []string {
	if p.IsZero() {
		return nil
	}
	return vectors(p.low, " ", p.Coefficients())
}

// poly2 emits vlo,zlo,vn,zn, then coefficients with v outermost.
func poly2(p Poly2) []string {
	vlo, vhi, vok := p.VRange()
	zlo, zhi, zok := p.ZRange()
	if !vok || !zok {
		return nil
	}
	v := vectors([]int32{vlo, zlo, vhi - vlo + 1, zhi - zlo + 1})
	for a := vlo; a <= vhi; a++ {
		for b := zlo; b <= zhi; b++ {
			v = append(v, one(p.Coefficient(a, b))...)
		}
	}
	return v
}

// pd emits n, then a,b,c,d,sign per crossing.
func pd(p PdCode) []string {
	v := one(p.CrossingCount())
	for x, c := range p.Crossings() {
		sign, _ := p.Sign(x)
		v = append(v, vectors(c, " ", sign)...)
	}
	return v
}

// braid emits strands followed by signed letters.
func braid(b BraidWord) []string { return vectors(b.Strands(), " ", b.Letters()) }
func one[V any](v V) []string    { return vectors(v) }
func flag(b bool) []string       { return one(map[bool]int{false: 0, true: 1}[b]) }
func order(o int) []string       { return one(max(-1, min(1, o))) }

// replayValue propagates constructor and function errors before serialization.
func replayValue[A, V any](a A, err error, f func(*A) (V, error), encode func(V) []string) ([]string, error) {
	if err != nil {
		return nil, err
	}
	v, e := f(&a)
	if e != nil {
		return nil, e
	}
	return encode(v), nil
}

func replayPD[V any](r *replayRow, f func(*PdCode) (V, error), encode func(V) []string) ([]string, error) {
	p, e := r.PD()
	return replayValue(p, e, f, encode)
}

func replayBraid[V any](r *replayRow, f func(*BraidWord) (V, error), encode func(V) []string) ([]string, error) {
	b, e := r.Braid(0)
	return replayValue(b, e, f, encode)
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	WorstError             big.Int
	failures               []string
}

func finish(t *testing.T, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("%s", failureText(failures))
	}
}

func failureText(failures []string) string {
	return fmt.Sprintf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
}

func errorOK(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(err, &e) && e.Name == name
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

// compareExact checks length and every integer, recording maximum absolute error.
func compareExact(t *testing.T, got []string, want string, worst *big.Int) bool {
	expected := exact(t, want)
	equal := len(got) == len(expected)
	for i, s := range got {
		v, ok := new(big.Int).SetString(s, 10)
		if !ok {
			return false
		}
		if i < len(expected) {
			diff := new(big.Int).Sub(v, expected[i])
			diff.Abs(diff)
			equal = equal && diff.Sign() == 0
			if diff.Cmp(worst) > 0 {
				worst.Set(diff)
			}
		}
	}
	return equal
}

// collectExact checks every O and present X value with integer equality; no tolerance.
func collectExact(t *testing.T, function string, f func(*replayRow) ([]string, error)) replayReport {
	var report replayReport
	replay(t, func(row []string) {
		if row[0] != function {
			return
		}
		report.Rows++
		r := &replayRow{t, row[2], row[3], row[4], row[6], row[7]}
		got, err := f(r)
		ok := false
		if row[5] != "-" {
			report.ErrorRows++
			ok = errorOK(row[5], err)
		} else {
			if r.x != "-" {
				report.XRows++
			}
			o := compareExact(t, got, r.oracle, &report.WorstError)
			x := r.x == "-" || compareExact(t, got, r.x, &report.WorstError)
			ok = err == nil && o && x
		}
		if !ok {
			report.failures = append(report.failures, fmt.Sprintf("%s case=%s ints=%s: got %v (%v), error=%s O=%s X=%s", function, row[1], r.ints, got, err, row[5], r.oracle, r.x))
		}
	})
	if report.Rows == 0 {
		report.failures = append(report.failures, "no rows of "+function)
	}
	return report
}

func replayExact(t *testing.T, function string, f func(*replayRow) ([]string, error)) replayReport {
	t.Helper()
	r := collectExact(t, function, f)
	finish(t, r.failures)
	t.Logf("%s rows=%d error_rows=%d x_rows=%d worst_error=%s", function, r.Rows, r.ErrorRows, r.XRows, r.WorstError.String())
	return r
}

// Given changed or absent results, when replay checks them, then it collects failures.
func TestReplayGuard(t *testing.T) {
	for _, name := range []string{"alexander_polynomial", "absent"} {
		r := collectExact(t, name, func(r *replayRow) ([]string, error) {
			v, err := replayPD(r, AlexanderPolynomial, laurent)
			if err == nil && len(v) > 1 {
				v[1] = "1.000001"
			}
			return v, err
		})
		require(t, len(r.failures) > 0 && strings.HasPrefix(failureText(r.failures), "failed rows"), r)
	}
	require(t, len(poly2(Poly2One())) == 5 && len(braid(BraidWord{})) == 1 && flag(true)[0] == "1" && order(-7)[0] == "-1", "encodings")
}
