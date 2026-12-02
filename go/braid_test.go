package knots

import (
	"errors"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

func require(t *testing.T, ok bool, detail any) {
	t.Helper()
	if !ok {
		t.Fatal(detail)
	}
}

func checkInput(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	require(t, errors.As(err, &e) && e.Name == name, err)
}

func integers(t *testing.T, text, sep string) []int {
	t.Helper()
	var out []int
	if text != "-" && text != "" {
		for _, s := range strings.Split(text, sep) {
			v, err := strconv.Atoi(s)
			require(t, err == nil, err)
			out = append(out, v)
		}
	}
	return out
}

func TestBraidWordWords(t *testing.T) {
	w, err := NewBraidWord(3, []int8{1, -2, 2})
	require(t, err == nil && w.Strands() == 3 && w.Len() == 3 && !w.IsEmpty() && slices.Equal(w.Inverse().Letters(), []int8{-2, 2, -1}) && w.Inverse().Inverse() == w, err)
	empty, err := NewBraidWord(4, nil)
	require(t, err == nil && empty.IsEmpty(), err)
	for _, c := range []struct {
		n    int
		w    []int8
		name string
	}{{1, nil, "strands"}, {17, []int8{1}, "strands"}, {3, []int8{0}, "letters"}, {3, []int8{-3}, "letters"}, {3, make([]int8, 65), "letters"}, {3, []int8{-128}, "letters"}} {
		_, err := NewBraidWord(c.n, c.w)
		checkInput(t, err, c.name)
	}
}

func TestBraidWordReplay(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	require(t, err == nil, err)
	rows, refused := 0, 0
	for _, r := range table.Rows {
		if r[3] == "-" {
			continue
		}
		for _, text := range strings.Split(r[3], "|") {
			parts := strings.Split(text, ":")
			n := integers(t, parts[0], ",")[0]
			var letters []int8
			for _, v := range integers(t, parts[1], ",") {
				require(t, v >= -128 && v <= 127, text)
				letters = append(letters, int8(v))
			}
			w, err := NewBraidWord(n, letters)
			rows++
			if r[5] == "InvalidInput:strands" || r[5] == "InvalidInput:letters" {
				checkInput(t, err, strings.TrimPrefix(r[5], "InvalidInput:"))
				refused++
			} else {
				require(t, err == nil && w.Len() == len(letters) && w.Strands() == n && slices.Equal(w.Letters(), letters) && w.Inverse().Inverse() == w, r[1])
			}
		}
	}
	require(t, rows > 0 && refused > 0, "empty replay")
	t.Logf("BraidWord replay: %d words, %d refused", rows, refused)
}
