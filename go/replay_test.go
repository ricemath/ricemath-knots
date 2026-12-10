package knots

import (
	"errors"
	"fmt"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

func vectors(v ...any) []string {
	return strings.Fields(strings.NewReplacer("[", " ", "]", " ").Replace(fmt.Sprint(v...)))
}

func laurent(p *LaurentPoly) []string {
	if p.IsZero() {
		return nil
	}
	return vectors(p.low, " ", p.Coefficients())
}

func pd(p *PdCode) []string {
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
		return laurent(&p)
	case PdCode:
		return pd(&p)
	default:
		return vectors(p)
	}
}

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
		if err, ok := out[1].Interface().(error); ok {
			return nil, err
		}
		return nil, fmt.Errorf("second result is %T, not error", out[1].Interface())
	}
	return replayEncode(out[0].Interface()), nil
}

type replayReport struct {
	Rows, ErrorRows int
	failures        []string
}

func errorOK(want string, err error) bool {
	var e *InvalidInputError
	return errors.As(err, &e) && want == "InvalidInput:"+e.Name || want == "NoValue" && errors.Is(err, ErrNoValue)
}

func compareExact(got []string, want string) bool {
	return strings.Join(got, ";") == want || len(got) == 0 && want == "-"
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
			o := compareExact(got, row[6])
			x := row[7] == "-" || compareExact(got, row[7])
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
	t.Logf("%s rows=%d error_rows=%d ", function, r.Rows, r.ErrorRows)
	return r
}

// Given a changed result or absent function, when replay checks it, then it fails.
func TestReplayGuard(t *testing.T) {
	r := collectExact(t, "alexander_polynomial", func(p *PdCode) (LaurentPoly, error) { v, e := AlexanderPolynomial(p); v.coeffs[0]++; return v, e })
	require(t, len(r.failures) > 0, r)
	require(t, len(collectExact(t, "absent", nil).failures) > 0, "missing rows")
	require(t, !compareExact([]string{"1.000001"}, "1"), "fractional perturbation")
}

// freshEncode writes a result in the layout of tests/sverif/generated/fresh_points.tsv.
func freshEncode(v any) []string {
	switch p := v.(type) {
	case bool:
		if p {
			return []string{"1"}
		}
		return []string{"0"}
	case Poly2:
		return encodeHomfly(&p)
	case BraidWord:
		return vectors(p.Strands(), " ", p.Letters())
	case []string:
		return p
	default:
		return replayEncode(v)
	}
}

// freshCall runs one fresh row through the Go function of its name, on the braid closure for
// diagram functions and on the braid words for braid functions.
func freshCall(t *testing.T, function, braid, ints string) (any, error) {
	words := strings.Split(braid, "|")
	a := rowWord(t, words[0])
	var lead []int
	if ints != "-" {
		lead = parse[[]int](t, "["+strings.ReplaceAll(ints, ";", ",")+"]")
	}
	closure := func() *PdCode { p, e := BraidClosure(&a); require(t, e == nil, e); return &p }
	switch function {
	case "braid_closure":
		return BraidClosure(&a)
	case "exponent_sum":
		return ExponentSum(&a), nil
	case "handle_reduce":
		return HandleReduce(&a)
	case "is_trivial_braid":
		return IsTrivialBraid(&a)
	case "braids_equal":
		b := rowWord(t, words[1])
		return BraidsEqual(&a, &b)
	case "sigma_compare":
		b := rowWord(t, words[1])
		return SigmaCompare(&a, &b)
	case "linking_number":
		return LinkingNumber(closure(), lead[0], lead[1])
	case "fox_coloring_count":
		return FoxColoringCount(closure(), parse[uint32](t, ints))
	case "fox_coloring_count_mod":
		return FoxColoringCountMod(closure(), parse[uint32](t, ints))
	case "is_fox_colorable", "burau_matrix", "remove_kinks":
		return freshVector(t, function, ints, &a, closure)
	}
	f, ok := map[string]any{
		"component_count": ComponentCount, "writhe": Writhe, "mirror": Mirror,
		"seifert_circle_count": SeifertCircleCount, "is_alternating": IsAlternating,
		"kauffman_bracket": KauffmanBracket, "jones_polynomial": JonesPolynomial,
		"alexander_polynomial": AlexanderPolynomial, "conway_polynomial": ConwayPolynomial,
		"knot_determinant": KnotDeterminant, "arf_invariant": ArfInvariant,
		"is_tricolorable": IsTricolorable, "homfly_polynomial": HomflyPolynomial,
		"all_a_state_circles": AllAStateCircles, "all_b_state_circles": AllBStateCircles,
		"is_plus_adequate": IsPlusAdequate, "is_minus_adequate": IsMinusAdequate,
		"braid_index_lower_bound": BraidIndexLowerBound, "kink_count": KinkCount,
	}[function]
	require(t, ok, "no Go function for "+function)
	out := reflect.ValueOf(f).Call([]reflect.Value{reflect.ValueOf(closure())})
	if len(out) > 1 && !out[1].IsNil() {
		err, isErr := out[1].Interface().(error)
		require(t, isErr, "second result is not an error")
		return nil, err
	}
	return out[0].Interface(), nil
}

// freshVector encodes the Fox colourability flag for the modulus of ints; the Burau matrix as
// strands, then the coefficient count and Laurent words per entry; the kink-free diagram as PD
// words, then circles.
func freshVector(t *testing.T, function, ints string, a *BraidWord, closure func() *PdCode) ([]string, error) {
	t.Helper()
	if function == "is_fox_colorable" {
		flag, err := IsFoxColorable(closure(), parse[uint32](t, ints))
		return freshEncode(flag), err
	}
	if function == "remove_kinks" {
		r, circles, err := RemoveKinks(closure())
		return append(pd(&r), vectors(circles)...), err
	}
	n := a.Strands()
	m := make([]LaurentPoly, n*n)
	size, err := BurauMatrix(a, m)
	v := vectors(n)
	for k := 0; err == nil && k < size; k++ {
		v = append(v, vectors(len(m[k].Coefficients()))...)
		v = append(v, laurent(&m[k])...)
	}
	return v, err
}

// Given the generated fresh points, when every row is replayed through the Go functions,
// then each result equals the generator value and all 31 functions of the file are covered.
func TestReplayFreshPoints(t *testing.T) {
	table, err := fixture.Read("../tests/sverif/generated/fresh_points.tsv")
	require(t, err == nil, err)
	counts := make(map[string]int)
	for _, row := range table.Rows {
		got, e := freshCall(t, row[0], row[1], row[2])
		counts[row[0]]++
		if e != nil || !compareExact(freshEncode(got), row[3]) {
			t.Errorf("%s %s: got %v (%v), want %s", row[0], row[1], freshEncode(got), e, row[3])
		}
	}
	require(t, len(counts) == 31, counts)
	t.Logf("fresh replay: %d rows, %d functions", len(table.Rows), len(counts))
}
