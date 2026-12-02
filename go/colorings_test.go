package knots

import (
	"errors"
	"math/big"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

func coloringPD(t *testing.T, text string) (PdCode, error) {
	t.Helper()
	if text == "-" {
		return PdCodeUnknot(), nil
	}
	return NewPdCode(parse[[][4]uint8](t, "[["+strings.ReplaceAll(text, ";", "],[")+"]]"))
}

// Given independent oracle rows, when replayed, then values and named errors match both routes.
func TestFoxColoringCountIsTricolorableFoxColoringCountModIsFoxColorableReplay(t *testing.T) {
	for _, file := range []struct {
		path   string
		counts map[string]int
	}{{"../tests/fixtures/exact.tsv", map[string]int{"fox_coloring_count": 406, "is_tricolorable": 71}}, {"../tests/data/coloring_mod.tsv", map[string]int{"fox_coloring_count_mod": 137, "is_fox_colorable": 137}}} {
		table, err := fixture.Read(file.path)
		require(t, err == nil, err)
		reports := make(map[string]replayReport)
		for _, row := range table.Rows {
			if _, ok := file.counts[row[0]]; !ok {
				continue
			}
			n := uint32(0)
			if row[4] != "-" {
				n = parse[uint32](t, row[4])
			}
			functions := map[string]any{
				"fox_coloring_count":     func(p *PdCode) (*big.Int, error) { return FoxColoringCount(p, n) },
				"is_tricolorable":        IsTricolorable,
				"fox_coloring_count_mod": func(p *PdCode) (*big.Int, error) { return FoxColoringCountMod(p, n) },
				"is_fox_colorable":       func(p *PdCode) (bool, error) { return IsFoxColorable(p, n) },
			}
			got, e := replayCall(t, row, functions[row[0]])
			r := reports[row[0]]
			r.Rows++
			if row[5] != "-" {
				r.ErrorRows++
				require(t, errorOK(row[5], e), row)
				if row[5] == "NoValue" {
					var detail *NoValueError
					require(t, errors.As(e, &detail), e)
				}
			} else {
				value := strings.NewReplacer("true", "1", "false", "0").Replace(strings.Join(got, ";"))
				require(t, e == nil && value == row[6] && (row[7] == "-" || value == row[7]), []any{row, got, e})
			}
			reports[row[0]] = r
		}
		for name, want := range file.counts {
			r := reports[name]
			require(t, r.Rows == want, r)
			t.Logf("%s rows=%d error_rows=%d", name, r.Rows, r.ErrorRows)
		}
	}
}

func coloringClosure(t *testing.T, strands int, letters []int8) PdCode {
	t.Helper()
	b, err := NewBraidWord(strands, letters)
	require(t, err == nil, err)
	pd, err := BraidClosure(&b)
	require(t, err == nil, err)
	return pd
}

func coloringCount(t *testing.T, pd *PdCode, n uint32, composite bool) *big.Int {
	t.Helper()
	f := FoxColoringCount
	if composite {
		f = FoxColoringCountMod
	}
	v, err := f(pd, n)
	require(t, err == nil, err)
	return v
}

// Given braid-built diagrams, when counted, then unknot, torus, figure-eight and split identities hold.
func TestFoxColoringCountProperties(t *testing.T) {
	unknot := PdCodeUnknot()
	trefoil := coloringClosure(t, 2, []int8{1, 1, 1})
	figure := coloringClosure(t, 3, []int8{1, -2, 1, -2})
	split := coloringClosure(t, 4, []int8{1, 1, 1, 3, 3, 3})
	require(t, !IsTricolorable(&unknot) && IsTricolorable(&trefoil) && !IsTricolorable(&figure) && IsTricolorable(&split), "tricoloring")
	for _, p := range []uint32{2, 3, 5, 7, 11, 13} {
		require(t, coloringCount(t, &unknot, p, false).Cmp(big.NewInt(int64(p))) == 0, p)
		one := coloringCount(t, &trefoil, p, false)
		require(t, coloringCount(t, &split, p, false).Cmp(new(big.Int).Mul(one, one)) == 0, p)
		for _, k := range []int{3, 5, 7} {
			letters := make([]int8, k)
			for i := range letters {
				letters[i] = 1
			}
			pd := coloringClosure(t, 2, letters)
			want := int64(p)
			if int(p) == k {
				want *= int64(k)
			}
			require(t, coloringCount(t, &pd, p, false).Cmp(big.NewInt(want)) == 0, []any{k, p})
		}
	}
	require(t, coloringCount(t, &figure, 5, false).Cmp(big.NewInt(5*5)) == 0, "figure-eight")
	for _, n := range []uint32{2, 4, 27, 65535} {
		require(t, coloringCount(t, &unknot, n, true).Cmp(big.NewInt(int64(n))) == 0, n)
		flag, err := IsFoxColorable(&unknot, n)
		require(t, err == nil && !flag, err)
	}
}

// Given refused moduli, when called, then errors.As exposes the Rust argument name before diagram access.
func TestFoxColoringCountRefusedPAndIsFoxColorableRefusedN(t *testing.T) {
	for _, p := range []uint32{0, 1, 4, 65536, 65537, ^uint32(0)} {
		_, err := FoxColoringCount(nil, p)
		var detail *InvalidInputError
		require(t, errors.As(err, &detail) && detail.Name == "p" && detail.Reason == "must be a prime below 2^16", err)
	}
	for _, n := range []uint32{0, 1, 65536, 65537, ^uint32(0)} {
		_, err := FoxColoringCountMod(nil, n)
		checkInput(t, err, "n")
		_, err = IsFoxColorable(nil, n)
		checkInput(t, err, "n")
	}
}

// Given valid composite fixture diagrams, when route P runs, then prime agreement, CRT and determinant identities hold.
func TestFoxColoringCountModRoutePIdentities(t *testing.T) {
	table, err := fixture.Read("../tests/data/coloring_mod.tsv")
	require(t, err == nil, err)
	for _, row := range table.Rows {
		if row[5] != "-" || row[4] != "2" || row[0] != "fox_coloring_count_mod" {
			continue
		}
		pd, e := coloringPD(t, row[2])
		require(t, e == nil, e)
		for _, p := range []uint32{2, 3, 5, 7, 65521} {
			a, ae := FoxColoringCountMod(&pd, p)
			b, be := FoxColoringCount(&pd, p)
			require(t, (ae == nil && be == nil && a.Cmp(b) == 0) || (errors.Is(ae, ErrNoValue) && errors.Is(be, ErrNoValue)), row[1])
		}
		coloringCompositeIdentities(t, &pd)
		for _, pair := range [][2]uint32{{3, 4}, {8, 9}, {25, 27}, {255, 257}} {
			a, b := coloringCount(t, &pd, pair[0], true), coloringCount(t, &pd, pair[1], true)
			require(t, coloringCount(t, &pd, pair[0]*pair[1], true).Cmp(new(big.Int).Mul(a, b)) == 0, pair)
		}
	}
}

func coloringCompositeIdentities(t *testing.T, pd *PdCode) {
	t.Helper()
	for _, n := range []uint32{4, 6, 8, 9, 12, 15, 25, 27, 32768, 59049, 65534, 65535} {
		count := coloringCount(t, pd, n, true)
		modulus := big.NewInt(int64(n))
		require(t, new(big.Int).Mod(count, modulus).Sign() == 0, n)
		flag, err := IsFoxColorable(pd, n)
		require(t, err == nil && flag == (count.Cmp(modulus) > 0), n)
		if det, e := KnotDeterminant(pd); e == nil {
			gcd := new(big.Int).GCD(nil, nil, new(big.Int).SetUint64(det), modulus)
			require(t, gcd.Cmp(big.NewInt(1)) != 0 || count.Cmp(modulus) == 0, n)
		}
	}
}
