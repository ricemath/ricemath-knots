//go:build cgo

package knotscgo

import (
	"encoding/json"
	"errors"
	"fmt"
	"reflect"
	"strconv"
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

func functions() []agreement {
	return []agreement{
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
}

func decode[T any](t testing.TB, text string) T {
	t.Helper()
	var v T
	if err := json.Unmarshal([]byte(text), &v); err != nil {
		t.Fatal(err)
	}
	return v
}

func diagram(t testing.TB, text string) (knots.PdCode, error) {
	t.Helper()
	if text == "-" {
		return knots.PdCodeUnknot(), nil
	}
	return knots.NewPdCode(decode[[][4]uint8](t, "[["+strings.ReplaceAll(text, ";", "],[")+"]]"))
}

func word(t testing.TB, text string) (knots.BraidWord, error) {
	t.Helper()
	p := strings.Split(text, ":")
	return knots.NewBraidWord(decode[int](t, p[0]), decode[[]int8](t, "["+p[1]+"]"))
}

func callRow(t testing.TB, row []string, f any) (any, error) {
	t.Helper()
	fn := reflect.ValueOf(f)
	var args []reflect.Value
	if fn.Type().In(0) == reflect.TypeFor[*knots.PdCode]() {
		pd, err := diagram(t, row[2])
		if err != nil {
			return nil, err
		}
		args = append(args, reflect.ValueOf(&pd))
	} else {
		for _, text := range strings.Split(row[3], "|") {
			b, err := word(t, text)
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

// Given every wrapped fixture row, when both implementations run, then exact values and error names match both oracle routes.
func TestFixtureAgreement(t *testing.T) {
	table, err := fixture.Read("../../tests/fixtures/exact.tsv")
	if err != nil {
		t.Fatal(err)
	}
	equal, total := 0, 0
	for _, f := range functions() {
		t.Run(f.name, func(t *testing.T) {
			rows := 0
			for _, r := range table.Rows {
				if r[0] != f.name {
					continue
				}
				rows++
				total++
				a, ae := callRow(t, r, f.goFn)
				b, be := callRow(t, r, f.cgoFn)
				if errorKind(ae) != r[5] || errorKind(be) != r[5] {
					t.Fatalf("%s: Go=%v cgo=%v want %s", r[1], ae, be, r[5])
				}
				if ae != nil {
					continue
				}
				av, bv := encode(a), encode(b)
				if av != r[6] || bv != r[6] || r[7] != "-" && (av != r[7] || bv != r[7]) {
					t.Fatalf("%s: Go=%s cgo=%s O=%s X=%s", r[1], av, bv, r[6], r[7])
				}
				equal++
			}
			if rows == 0 {
				t.Fatal("no fixture rows")
			}
		})
	}
	t.Logf("equal bits: %d successful rows; %d total rows", equal, total)
}

// Given eight concurrent callers with distinct inputs, when C calls overlap, then each retains its own result and error detail.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for id, p := range []uint32{2, 3, 4, 5, 6, 7, 8, 9} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			pd := knots.PdCodeUnknot()
			for iteration := 0; iteration < 20; iteration++ {
				a, ae := knots.FoxColoringCount(&pd, p)
				b, be := FoxColoringCount(&pd, p)
				if errorKind(ae) != errorKind(be) || ae == nil && a.Cmp(b) != 0 {
					t.Errorf("caller %d: Go=%v/%v cgo=%v/%v", id, a, ae, b, be)
				}
				_, ae = knots.LinkingNumber(&pd, id, id+1)
				_, be = LinkingNumber(&pd, id, id+1)
				var x, y *knots.InvalidInputError
				if !errors.As(ae, &x) || !errors.As(be, &y) || *x != *y {
					t.Errorf("caller %d: Go=%v cgo=%v", id, ae, be)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark(b *testing.B, name string, f any) {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/exact.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, r := range table.Rows {
		if r[0] != name || r[5] != "-" {
			continue
		}
		pd, err := diagram(b, r[2])
		if err != nil {
			b.Fatal(err)
		}
		b.ResetTimer()
		switch fn := f.(type) {
		case func(*knots.PdCode) (knots.Poly2, error):
			for i := 0; i < b.N; i++ {
				if _, err := fn(&pd); err != nil {
					b.Fatal(err)
				}
			}
		case func(*knots.PdCode) (knots.LaurentPoly, error):
			for i := 0; i < b.N; i++ {
				if _, err := fn(&pd); err != nil {
					b.Fatal(err)
				}
			}
		default:
			b.Fatal("unsupported benchmark function")
		}
		return
	}
	b.Fatal("no successful fixture row for " + strconv.Quote(name))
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
