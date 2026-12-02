package knots

import (
	"errors"
	"fmt"
	"math/big"
	"reflect"
	"strings"
	"testing"
)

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

func vectors(v ...any) []string {
	return strings.Fields(strings.NewReplacer("[", " ", "]", " ").Replace(fmt.Sprint(v...)))
}

func laurent(p LaurentPoly) []string {
	if p.IsZero() {
		return nil
	}
	return vectors(p.low, " ", p.Coefficients())
}

func pd(p PdCode) []string {
	v := vectors(p.CrossingCount())
	for x, c := range p.Crossings() {
		sign, _ := p.Sign(x)
		v = append(v, vectors(c, " ", sign)...)
	}
	return v
}

func replayEncode(v any) []string {
	switch p := v.(type) {
	case LaurentPoly:
		return laurent(p)
	case PdCode:
		return pd(p)
	default:
		return vectors(p)
	}
}

// replayCall accepts function values with a diagram or braid argument, retaining constructor errors.
func replayCall(t *testing.T, row []string, f any) ([]string, error) {
	fn := reflect.ValueOf(f)
	var input any
	var err error
	if fn.Type().In(0) == reflect.TypeFor[*PdCode]() {
		text := "[]"
		if row[2] != "-" {
			text = "[[" + strings.ReplaceAll(row[2], ";", "],[") + "]]"
		}
		p, e := NewPdCode(parse[[][4]uint8](t, text))
		input, err = &p, e
	} else {
		parts := strings.Split(row[3], ":")
		b, e := NewBraidWord(parse[int](t, parts[0]), parse[[]int8](t, "["+parts[1]+"]"))
		input, err = &b, e
	}
	if err != nil {
		return nil, err
	}
	out := fn.Call([]reflect.Value{reflect.ValueOf(input)})
	if len(out) > 1 && !out[1].IsNil() {
		return nil, out[1].Interface().(error)
	}
	return replayEncode(out[0].Interface()), nil
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	WorstError             big.Int
	failures               []string
}

func errorOK(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(err, &e) && e.Name == name
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

// compareExact uses integer equality and records the largest absolute coefficient error.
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

func collectExact(t *testing.T, function string, f any) replayReport {
	var report replayReport
	replay(t, func(row []string) {
		if row[0] != function {
			return
		}
		report.Rows++
		got, err := replayCall(t, row, f)
		ok := errorOK(row[5], err)
		if row[5] != "-" {
			report.ErrorRows++
		} else {
			o := compareExact(t, got, row[6], &report.WorstError)
			x := row[7] == "-" || compareExact(t, got, row[7], &report.WorstError)
			if row[7] != "-" {
				report.XRows++
			}
			ok = err == nil && o && x
		}
		if !ok {
			report.failures = append(report.failures, fmt.Sprintf("%s case=%s: got %v (%v), want %s O=%s X=%s", function, row[1], got, err, row[5], row[6], row[7]))
		}
	})
	if report.Rows == 0 {
		report.failures = append(report.failures, "no rows of "+function)
	}
	return report
}

func replayExact(t *testing.T, function string, f any) replayReport {
	t.Helper()
	r := collectExact(t, function, f)
	if len(r.failures) > 0 {
		t.Errorf("failed rows: %v", r.failures)
	}
	t.Logf("%s rows=%d error_rows=%d x_rows=%d worst_error=%s", function, r.Rows, r.ErrorRows, r.XRows, r.WorstError.String())
	return r
}

// Given a changed result or absent function, when replay checks it, then it fails.
func TestReplayGuard(t *testing.T) {
	r := collectExact(t, "alexander_polynomial", func(p *PdCode) (LaurentPoly, error) { v, e := AlexanderPolynomial(p); v.coeffs[0]++; return v, e })
	require(t, len(r.failures) > 0, r)
	require(t, len(collectExact(t, "absent", nil).failures) > 0, "missing rows")
	var worst big.Int
	require(t, !compareExact(t, []string{"1.000001"}, "1", &worst), "fractional perturbation")
}
