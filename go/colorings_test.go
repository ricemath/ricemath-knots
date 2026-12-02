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

func coloringActual(t *testing.T, row []string) (string, error) {
	t.Helper()
	pd, err := coloringPD(t, row[2])
	if err != nil {
		return "", err
	}
	if row[0] == "is_tricolorable" {
		if IsTricolorable(&pd) {
			return "1", nil
		}
		return "0", nil
	}
	n := parse[uint32](t, row[4])
	if row[0] == "is_fox_colorable" {
		flag, e := IsFoxColorable(&pd, n)
		if flag {
			return "1", e
		}
		return "0", e
	}
	var count *big.Int
	if row[0] == "fox_coloring_count" {
		count, err = FoxColoringCount(&pd, n)
	} else {
		count, err = FoxColoringCountMod(&pd, n)
	}
	if err != nil {
		return "", err
	}
	return count.String(), nil
}

func coloringReplay(t *testing.T, path string, counts map[string]int) {
	t.Helper()
	table, err := fixture.Read(path)
	require(t, err == nil, err)
	reports := make(map[string]replayReport)
	for _, row := range table.Rows {
		if _, ok := counts[row[0]]; !ok {
			continue
		}
		r := reports[row[0]]
		r.Rows++
		got, e := coloringActual(t, row)
		if row[5] != "-" {
			r.ErrorRows++
			require(t, errorOK(row[5], e), row)
			if row[5] == "NoValue" {
				var detail *NoValueError
				require(t, errors.As(e, &detail), e)
			}
		} else {
			require(t, e == nil && got == row[6] && (row[7] == "-" || got == row[7]), []any{row, got, e})
		}
		reports[row[0]] = r
	}
	for name, want := range counts {
		r := reports[name]
		require(t, r.Rows == want, r)
		t.Logf("%s rows=%d error_rows=%d", name, r.Rows, r.ErrorRows)
	}
}

// Given exact oracle rows, when coloring functions replay them, then values and named errors agree.
func TestFoxColoringCountIsTricolorableReplay(t *testing.T) {
	coloringReplay(t, "../tests/fixtures/exact.tsv", map[string]int{"fox_coloring_count": 406, "is_tricolorable": 71})
}

// Given composite oracle rows, when both functions replay them, then O and X agree exactly.
func TestFoxColoringCountModIsFoxColorableReplay(t *testing.T) {
	coloringReplay(t, "../tests/data/coloring_mod.tsv", map[string]int{"fox_coloring_count_mod": 137, "is_fox_colorable": 137})
}

func coloringClosure(t *testing.T, strands int, letters []int8) PdCode {
	t.Helper()
	b, err := NewBraidWord(strands, letters)
	require(t, err == nil, err)
	pd, err := BraidClosure(&b)
	require(t, err == nil, err)
	return pd
}

func coloringCount(t *testing.T, pd *PdCode, p uint32) *big.Int {
	t.Helper()
	v, err := FoxColoringCount(pd, p)
	require(t, err == nil, err)
	return v
}

func coloringCountMod(t *testing.T, pd *PdCode, n uint32) *big.Int {
	t.Helper()
	v, err := FoxColoringCountMod(pd, n)
	require(t, err == nil, err)
	return v
}

// Given the unknot, when counted, then only constant colorings exist for every tested modulus.
func TestFoxColoringCountUnknot(t *testing.T) {
	pd := PdCodeUnknot()
	for _, p := range []uint32{2, 3, 5, 7} {
		require(t, coloringCount(t, &pd, p).Cmp(big.NewInt(int64(p))) == 0, p)
	}
	require(t, !IsTricolorable(&pd), pd)
	for _, n := range []uint32{2, 4, 27, 65535} {
		require(t, coloringCountMod(t, &pd, n).Cmp(big.NewInt(int64(n))) == 0, n)
		flag, err := IsFoxColorable(&pd, n)
		require(t, err == nil && !flag, err)
	}
}

// Given braid-built trefoil and figure-eight diagrams, when counted, then their defining identities hold.
func TestFoxColoringCountTrefoilAndFigureEight(t *testing.T) {
	for _, tc := range []struct {
		strands int
		letters []int8
		prime   uint32
		factor  int64
		tri     bool
	}{
		{2, []int8{1, 1, 1}, 3, 3, true}, {2, []int8{1, 1, 1}, 5, 1, true}, {3, []int8{1, -2, 1, -2}, 5, 5, false},
	} {
		pd := coloringClosure(t, tc.strands, tc.letters)
		want := new(big.Int).Mul(big.NewInt(int64(tc.prime)), big.NewInt(tc.factor))
		require(t, coloringCount(t, &pd, tc.prime).Cmp(want) == 0, tc)
		require(t, IsTricolorable(&pd) == tc.tri, tc)
	}
}

// Given torus knots with determinant k, when p-colorings are counted, then the count is p*gcd(p,k).
func TestFoxColoringCountTorusKnotsByDeterminant(t *testing.T) {
	for _, k := range []int{3, 5, 7} {
		letters := make([]int8, k)
		for i := range letters {
			letters[i] = 1
		}
		pd := coloringClosure(t, 2, letters)
		for _, p := range []uint32{2, 3, 5, 7, 11, 13} {
			want := int64(p)
			if int(p) == k {
				want *= int64(k)
			}
			require(t, coloringCount(t, &pd, p).Cmp(big.NewInt(want)) == 0, []any{k, p})
		}
	}
}

// Given a split union of two braid-built trefoils, when counted, then counts multiply.
func TestFoxColoringCountSplitUnionMultiplies(t *testing.T) {
	part := coloringClosure(t, 2, []int8{1, 1, 1})
	split := coloringClosure(t, 4, []int8{1, 1, 1, 3, 3, 3})
	for _, p := range []uint32{2, 3, 5, 7, 11, 13} {
		one := coloringCount(t, &part, p)
		require(t, coloringCount(t, &split, p).Cmp(new(big.Int).Mul(one, one)) == 0, p)
	}
	require(t, IsTricolorable(&split), split)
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
			a, b := coloringCountMod(t, &pd, pair[0]), coloringCountMod(t, &pd, pair[1])
			require(t, coloringCountMod(t, &pd, pair[0]*pair[1]).Cmp(new(big.Int).Mul(a, b)) == 0, pair)
		}
	}
}

func coloringCompositeIdentities(t *testing.T, pd *PdCode) {
	t.Helper()
	for _, n := range []uint32{4, 6, 8, 9, 12, 15, 25, 27, 32768, 59049, 65534, 65535} {
		count := coloringCountMod(t, pd, n)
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
