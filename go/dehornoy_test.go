package knots

import (
	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
	"strings"
	"testing"
)

func rowWord(t *testing.T, text string) (BraidWord, error) {
	t.Helper()
	parts := strings.Split(text, ":")
	return NewBraidWord(parse[int](t, parts[0]), parse[[]int8](t, "["+parts[1]+"]"))
}
func rowPD(t *testing.T, text string) (PdCode, error) {
	t.Helper()
	if text == "-" {
		return PdCodeUnknot(), nil
	}
	return NewPdCode(parse[[][4]uint8](t, "[["+strings.ReplaceAll(text, ";", "],[")+"]]"))
}
func flag(b bool) []string {
	if b {
		return vectors(1)
	}
	return vectors(0)
}
func rowResult(t *testing.T, row []string, got []string, err error) {
	t.Helper()
	if row[5] != "-" {
		require(t, errorOK(row[5], err), row)
		return
	}
	require(t, err == nil && compareExact(got, row[6]) && (row[7] == "-" || compareExact(got, row[7])), []any{row[:2], got, err, row[6:]})
}
func replayTable(t *testing.T, path string, f func([]string) ([]string, error)) int {
	t.Helper()
	table, err := fixture.Read(path)
	require(t, err == nil, err)
	for _, r := range table.Rows {
		got, e := f(r)
		rowResult(t, r, got, e)
	}
	t.Logf("%s rows=%d", path, len(table.Rows))
	return len(table.Rows)
}
func dehornoyRow(t *testing.T, row []string) ([]string, error) {
	a, err := rowWord(t, strings.Split(row[3], "|")[0])
	if err != nil {
		return nil, err
	}
	switch row[0] {
	case "handle_reduce":
		r, e := HandleReduce(&a)
		return vectors(r.Strands(), " ", r.Letters()), e
	case "is_trivial_braid":
		r, e := IsTrivialBraid(&a)
		return flag(r), e
	}
	b, err := rowWord(t, strings.Split(row[3], "|")[1])
	if err != nil {
		return nil, err
	}
	if row[0] == "braids_equal" {
		r, e := BraidsEqual(&a, &b)
		return flag(r), e
	}
	r, e := SigmaCompare(&a, &b)
	return vectors(r), e
}

// Given exact braid rows, when reduction and comparison run, then both routes and error names agree.
func TestHandleReduceIsTrivialBraidBraidsEqualSigmaCompareReplay(t *testing.T) {
	counts := map[string]int{"handle_reduce": 61, "is_trivial_braid": 61, "braids_equal": 59, "sigma_compare": 59}
	errors := map[string]int{"handle_reduce": 2, "is_trivial_braid": 1, "braids_equal": 22, "sigma_compare": 22}
	for name, count := range counts {
		rows, errs := 0, 0
		replay(t, func(row []string) {
			if row[0] != name {
				return
			}
			rows++
			if row[5] != "-" {
				errs++
			}
			got, e := dehornoyRow(t, row)
			rowResult(t, row, got, e)
		})
		require(t, rows == count && errs == errors[name], rows)
		t.Logf("%s rows=%d error_rows=%d", name, rows, errs)
	}
}
func burauRow(t *testing.T, row []string) ([]string, error) {
	b, err := rowWord(t, row[3])
	if err != nil {
		return nil, err
	}
	n := b.Strands()
	size := n * n
	if row[4] != "-" {
		size = parse[int](t, row[4])
	}
	sentinel := LaurentPolyMonomial(7, 3)
	out := make([]LaurentPoly, size+1)
	for i := range out {
		out[i] = sentinel
	}
	end := size
	if size == n*n {
		end++
	}
	count, err := BurauMatrix(&b, out[:end])
	require(t, out[size] == sentinel, "tail changed")
	if err != nil {
		if errorOK("InvalidInput:out", err) {
			for _, p := range out {
				require(t, p == sentinel, "short buffer changed")
			}
		}
		return nil, err
	}
	require(t, count == n*n, count)
	got := vectors(n)
	for _, p := range out[:count] {
		got = append(got, vectors(p.length)...)
		got = append(got, laurent(p)...)
	}
	burauProperties(t, n, out[:count])
	return got, nil
}
func burauProperties(t *testing.T, n int, out []LaurentPoly) {
	t.Helper()
	for r := 0; r < n; r++ {
		sum := LaurentPolyZero()
		col := int64(0)
		for c := 0; c < n; c++ {
			var e error
			sum, e = sum.CheckedAdd(out[r*n+c])
			require(t, e == nil, e)
			v, e := out[r*n+c].Evaluate(1)
			require(t, e == nil && (v.Int64() == 0 || v.Int64() == 1), v)
			v, e = out[c*n+r].Evaluate(1)
			require(t, e == nil, e)
			col += v.Int64()
		}
		require(t, sum == LaurentPolyOne() && col == 1, "matrix properties")
	}
}

// Given Burau oracle rows, when matrices are written, then entries, errors and untouched tails agree.
func TestBurauMatrixReplay(t *testing.T) {
	require(t, replayTable(t, "../tests/data/burau.tsv", func(r []string) ([]string, error) { return burauRow(t, r) }) == 66, "rows")
}
