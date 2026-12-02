//go:build cgo

package knotscgo

import (
	"encoding/json"
	"errors"
	"fmt"
	"reflect"
	"strings"
	"sync"
	"testing"

	knots "github.com/ricemath/ricemath-knots-rust/go"
	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

type agreement struct {
	name        string
	goFn, cgoFn any
}

var functions = []agreement{
	{"component_count", knots.ComponentCount, ComponentCount},
	{"writhe", knots.Writhe, Writhe},
	{"linking_number", knots.LinkingNumber, LinkingNumber},
	{"braid_closure", knots.BraidClosure, BraidClosure},
	{"exponent_sum", knots.ExponentSum, ExponentSum},
	{"kauffman_bracket", knots.KauffmanBracket, KauffmanBracket},
	{"jones_polynomial", knots.JonesPolynomial, JonesPolynomial},
	{"alexander_polynomial", knots.AlexanderPolynomial, AlexanderPolynomial},
	{"conway_polynomial", knots.ConwayPolynomial, ConwayPolynomial},
	{"knot_determinant", knots.KnotDeterminant, KnotDeterminant},
	{"homfly_polynomial", knots.HomflyPolynomial, HomflyPolynomial},
	{"handle_reduce", knots.HandleReduce, HandleReduce},
	{"is_trivial_braid", knots.IsTrivialBraid, IsTrivialBraid},
	{"braids_equal", knots.BraidsEqual, BraidsEqual},
	{"sigma_compare", knots.SigmaCompare, SigmaCompare},
	{"fox_coloring_count", knots.FoxColoringCount, FoxColoringCount},
	{"is_tricolorable", knots.IsTricolorable, IsTricolorable},
	{"mirror", knots.Mirror, Mirror},
	{"seifert_circle_count", knots.SeifertCircleCount, SeifertCircleCount},
	{"is_alternating", knots.IsAlternating, IsAlternating},
}

func decode[T any](t testing.TB, text string) T {
	t.Helper()
	var v T
	if err := json.Unmarshal([]byte(text), &v); err != nil {
		t.Fatal(err)
	}
	return v
}

func parsePD(t testing.TB, text string) (knots.PdCode, error) {
	t.Helper()
	if text == "-" {
		return knots.PdCodeUnknot(), nil
	}
	return knots.NewPdCode(decode[[][4]uint8](t, "[["+strings.ReplaceAll(text, ";", "],[")+"]]"))
}

func parseBraid(t testing.TB, text string) (knots.BraidWord, error) {
	t.Helper()
	p := strings.Split(text, ":")
	return knots.NewBraidWord(decode[int](t, p[0]), decode[[]int8](t, "["+p[1]+"]"))
}

func callRow(t testing.TB, row []string, f any) (any, error) {
	t.Helper()
	fn := reflect.ValueOf(f)
	var args []reflect.Value
	if fn.Type().In(0) == reflect.TypeFor[*knots.PdCode]() {
		pd, err := parsePD(t, row[2])
		if err != nil {
			return nil, err
		}
		args = append(args, reflect.ValueOf(&pd))
	} else {
		for _, text := range strings.Split(row[3], "|") {
			b, err := parseBraid(t, text)
			if err != nil {
				return nil, err
			}
			args = append(args, reflect.ValueOf(&b))
		}
	}
	if row[4] != "-" {
		for _, text := range strings.Split(row[4], ";") {
			n := decode[int64](t, text)
			args = append(args, reflect.ValueOf(n).Convert(fn.Type().In(len(args))))
		}
	}
	out := fn.Call(args)
	if len(out) > 1 && !out[1].IsNil() {
		return nil, out[1].Interface().(error)
	}
	return out[0].Interface(), nil
}

func vector(v ...any) string {
	return strings.Join(strings.Fields(strings.NewReplacer("[", " ", "]", " ").Replace(fmt.Sprint(v...))), ";")
}

func encode(v any) string {
	switch p := v.(type) {
	case knots.LaurentPoly:
		if p.IsZero() {
			return "-"
		}
		lo, _ := p.LowExponent()
		return vector(lo, " ", p.Coefficients())
	case knots.Poly2:
		vl, vh, ok := p.VRange()
		if !ok {
			return "-"
		}
		zl, zh, _ := p.ZRange()
		fields := []string{vector(vl, " ", zl, " ", vh-vl+1, " ", zh-zl+1)}
		for a := vl; a <= vh; a++ {
			for b := zl; b <= zh; b++ {
				fields = append(fields, vector(p.Coefficient(a, b)))
			}
		}
		return strings.Join(fields, ";")
	case knots.PdCode:
		fields := []string{vector(p.CrossingCount())}
		for i, c := range p.Crossings() {
			s, _ := p.Sign(i)
			fields = append(fields, vector(c, " ", s))
		}
		return strings.Join(fields, ";")
	case knots.BraidWord:
		return vector(p.Strands(), " ", p.Letters())
	case bool:
		if p {
			return "1"
		}
		return "0"
	default:
		return vector(p)
	}
}

func errorKind(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *knots.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	var missing *knots.NoValueError
	if errors.As(err, &missing) {
		return "NoValue"
	}
	return "unexpected: " + err.Error()
}

// checkRow returns one for a successful value and zero for an expected error.
func checkRow(t *testing.T, r []string, f agreement) int {
	t.Helper()
	a, ae := callRow(t, r, f.goFn)
	b, be := callRow(t, r, f.cgoFn)
	if errorKind(ae) != r[5] || errorKind(be) != r[5] {
		t.Fatalf("%s/%s: Go=%v cgo=%v want %s", r[0], r[1], ae, be, r[5])
	}
	if ae != nil {
		return 0
	}
	av, bv := encode(a), encode(b)
	if av != r[6] || bv != r[6] || r[7] != "-" && (av != r[7] || bv != r[7]) {
		t.Fatalf("%s/%s: Go=%s cgo=%s O=%s X=%s", r[0], r[1], av, bv, r[6], r[7])
	}
	return 1
}

// Given every fixture row, when both packages run, then values and errors match the oracle.
func TestFixtureAgreement(t *testing.T) {
	table := must(fixture.Read("../../tests/fixtures/exact.tsv"))
	equal, total := 0, 0
	for _, f := range functions {
		rows := 0
		for _, r := range table.Rows {
			if r[0] == f.name {
				equal += checkRow(t, r, f)
				rows++
			}
		}
		if rows == 0 {
			t.Fatal("no rows for " + f.name)
		}
		total += rows
	}
	t.Logf("equal bits: %d successful rows; %d total rows", equal, total)
}

// Given eight callers with distinct valid and invalid rows, when calls overlap, then each retains its result and error name.
func TestConcurrentCalls(t *testing.T) {
	table := must(fixture.Read("../../tests/fixtures/exact.tsv"))
	var wg sync.WaitGroup
	for id := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := id; i < len(table.Rows); i += 8 {
				for _, f := range functions {
					if table.Rows[i][0] == f.name {
						checkRow(t, table.Rows[i], f)
					}
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark[T any](b *testing.B, name string, fn func(*knots.PdCode) (T, error)) {
	b.Helper()
	table := must(fixture.Read("../../tests/fixtures/exact.tsv"))
	for _, r := range table.Rows {
		if r[0] != name || r[5] != "-" {
			continue
		}
		pd := must(parsePD(b, r[2]))
		b.ResetTimer()
		for i := 0; i < b.N; i++ {
			if _, err := fn(&pd); err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("no successful fixture row for " + name)
}

func BenchmarkHomflyPolynomialGo(b *testing.B) {
	benchmark(b, "homfly_polynomial", knots.HomflyPolynomial)
}

func BenchmarkHomflyPolynomialCgo(b *testing.B) { benchmark(b, "homfly_polynomial", HomflyPolynomial) }

func BenchmarkAlexanderPolynomialGo(b *testing.B) {
	benchmark(b, "alexander_polynomial", knots.AlexanderPolynomial)
}

func BenchmarkAlexanderPolynomialCgo(b *testing.B) {
	benchmark(b, "alexander_polynomial", AlexanderPolynomial)
}
