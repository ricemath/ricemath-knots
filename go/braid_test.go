package knots

import (
	"errors"
	"reflect"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

func checkInput(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, err)
	}
}

func integers(t *testing.T, text, sep string) []int {
	t.Helper()
	var out []int
	if text == "-" || text == "" {
		return out
	}
	for _, s := range strings.Split(text, sep) {
		v, err := strconv.Atoi(s)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func TestBraidWordWords(t *testing.T) {
	w, err := NewBraidWord(3, []int8{1, -2, 2})
	if err != nil || w.Strands() != 3 || w.Len() != 3 || w.IsEmpty() || !reflect.DeepEqual(w.Inverse().Letters(), []int8{-2, 2, -1}) || w.Inverse().Inverse() != w {
		t.Fatalf("word: %+v %v", w, err)
	}
	empty, err := NewBraidWord(4, nil)
	if err != nil || !empty.IsEmpty() {
		t.Fatal(empty, err)
	}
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
	if err != nil {
		t.Fatal(err)
	}
	rows, refused := 0, 0
	for _, r := range table.Rows {
		if r[3] == "-" {
			continue
		}
		for _, text := range strings.Split(r[3], "|") {
			parts := strings.Split(text, ":")
			n := integers(t, parts[0], ",")[0]
			var letters []int8
			if parts[1] != "" && parts[1] != "-" {
				for _, text := range strings.Split(parts[1], ",") {
					v, err := strconv.ParseInt(text, 10, 8)
					if err != nil {
						t.Fatal(err)
					}
					letters = append(letters, int8(v))
				}
			}

			w, err := NewBraidWord(n, letters)
			rows++
			if r[5] == "InvalidInput:strands" || r[5] == "InvalidInput:letters" {
				checkInput(t, err, strings.TrimPrefix(r[5], "InvalidInput:"))
				refused++
				continue
			}
			if err != nil || w.Len() != len(letters) || w.Strands() != n || !reflect.DeepEqual(w.Letters(), append([]int8{}, letters...)) || w.Inverse().Inverse() != w {
				t.Fatalf("%s: %v", r[1], err)
			}
		}
	}
	if rows == 0 || refused == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("BraidWord replay: %d words, %d refused", rows, refused)
}
