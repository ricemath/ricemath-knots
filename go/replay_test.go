package knots

import (
	"encoding/json"
	"errors"
	"fmt"
	"math/big"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

// replayRow preserves constructor errors; malformed fixture syntax panics, as in Rust.
type replayRow struct{ pdText, braidText, ints, oracle, x string }

func decodeReplay[V any](text string) V {
	var v V
	if err := json.Unmarshal([]byte(text), &v); err != nil {
		panic(err)
	}
	return v
}

func crossings(field string) [][4]uint8 {
	if field == "-" {
		return nil
	}
	return decodeReplay[[][4]uint8]("[[" + strings.ReplaceAll(field, ";", "],[") + "]]")
}

func exact(field string) []*big.Int {
	if field == "-" {
		return nil
	}
	v := decodeReplay[[]*big.Int]("[" + strings.ReplaceAll(field, ";", ",") + "]")
	for _, x := range v {
		if _, err := checkedInt128(x); err != nil {
			panic(err)
		}
	}
	return v
}
func (r *replayRow) PD() (PdCode, error) { return NewPdCode(crossings(r.pdText)) }
func (r *replayRow) Ints() []*big.Int    { return exact(r.ints) }
func (r *replayRow) Braid(k int) (BraidWord, error) {
	n, letters, ok := strings.Cut(strings.Split(r.braidText, "|")[k], ":")
	if !ok {
		panic("bad braid " + r.braidText)
	}
	return NewBraidWord(decodeReplay[int](n), decodeReplay[[]int8]("["+letters+"]"))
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
	expected := exact(want)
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
		if r.x != "-" {
			report.XRows++
		}
		for _, route := range []struct{ name, value string }{{"O", r.oracle}, {"X", r.x}} {
			if (route.name == "O" || route.value != "-") && !compareExact(got, route.value, &report.WorstError) {
				failures = append(failures, fmt.Sprintf("%s: route %s: got %v, oracle %s", at, route.name, got, route.value))
			}
		}
	}
	if report.Rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	finish(t, failures)
	t.Logf("exact.tsv %s: rows=%d error_rows=%d x_rows=%d worst_error=%s", function, report.Rows, report.ErrorRows, report.XRows, report.WorstError.String())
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
			v, e := replayPD(r, AlexanderPolynomial, laurent)
			if e == nil && len(v) > 1 {
				v[1] = "1.000001"
			}
			return v, e
		})
		require(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows"), c.messages)
	}
	require(t, len(poly2(Poly2One())) == 5 && len(braid(BraidWord{})) == 1 && flag(true)[0] == "1" && order(-7)[0] == "-1", "encodings")
}
