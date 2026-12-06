package knots

import (
	"encoding/json"
	"errors"
	"slices"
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

func parse[T any](t *testing.T, text string) (out T) {
	t.Helper()
	require(t, json.Unmarshal([]byte(text), &out) == nil, text)
	return out
}

func replay(t *testing.T, run func([]string)) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	require(t, err == nil, err)
	for _, r := range table.Rows {
		run(r)
	}
	require(t, len(table.Rows) > 0, "empty replay")
	t.Logf("%s replay: %d rows", t.Name(), len(table.Rows))
}

func TestBraidWordWords(t *testing.T) {
	w, err := NewBraidWord(3, []int8{1, -2, 2})
	inv := w.Inverse()
	back := inv.Inverse()
	require(t, err == nil && w.Strands() == 3 && w.Len() == 3 && !w.IsEmpty() && slices.Equal(inv.Letters(), []int8{-2, 2, -1}) && back == w, err)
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
	replay(t, func(r []string) {
		if r[3] == "-" {
			return
		}
		for _, text := range strings.Split(r[3], "|") {
			parts := strings.Split(text, ":")
			n := parse[int](t, parts[0])
			letters := parse[[]int8](t, "["+strings.TrimSuffix(parts[1], "-")+"]")
			w, err := NewBraidWord(n, letters)
			if r[5] == "InvalidInput:strands" || r[5] == "InvalidInput:letters" {
				checkInput(t, err, strings.TrimPrefix(r[5], "InvalidInput:"))
			} else {
				inv := w.Inverse()
				require(t, err == nil && w.Strands() == n && w.Len() == len(letters) && w.IsEmpty() == (len(letters) == 0) && slices.Equal(w.Letters(), letters) && inv.Inverse() == w, r[1])
			}
		}
	})
}
