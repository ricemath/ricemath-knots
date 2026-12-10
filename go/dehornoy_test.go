package knots

import (
	"slices"
	"strings"
	"testing"
)

func rowWord(t *testing.T, text string) BraidWord {
	parts := strings.Split(text, ":")
	return alexValue(NewBraidWord(parse[int](t, parts[0]), parse[[]int8](t, "["+parts[1]+"]")))
}

// Given braid oracle rows, when reduction and comparisons run, then exact results and errors agree.
func TestHandleReduceIsTrivialBraidBraidsEqualSigmaCompareReplay(t *testing.T) {
	replayPort(t, "testdata/fixtures/exact.tsv", func(r []string) map[string]any {
		parts := strings.Split(r[3], "|")
		r[3] = parts[0]
		return map[string]any{
			"handle_reduce": func(b *BraidWord) ([]string, error) {
				w, e := HandleReduce(b)
				return vectors(w.Strands(), " ", w.Letters()), e
			},
			"is_trivial_braid": IsTrivialBraid,
			"braids_equal":     func(a *BraidWord) (bool, error) { b := rowWord(t, parts[1]); return BraidsEqual(a, &b) },
			"sigma_compare":    func(a *BraidWord) (int, error) { b := rowWord(t, parts[1]); return SigmaCompare(a, &b) },
		}
	}, 240)
}

// Given Burau oracle rows, when matrices are written, then entries, errors and buffer boundaries agree.
func TestBurauMatrixReplay(t *testing.T) {
	replayPort(t, repoPath(t, "tests/data/burau.tsv"), func(r []string) map[string]any {
		return map[string]any{"burau_matrix": func(b *BraidWord) ([]string, error) {
			n := b.Strands()
			size := n * n
			if r[4] != "-" {
				size = parse[int](t, r[4])
			}
			sentinel := LaurentPolyMonomial(7, 3)
			out := slices.Repeat([]LaurentPoly{sentinel}, size+1)
			end := size
			if size == n*n {
				end++
			}
			count, e := BurauMatrix(b, out[:end])
			require(t, out[size] == sentinel, "tail changed")
			if errorOK("InvalidInput:out", e) {
				require(t, !slices.ContainsFunc(out, func(p LaurentPoly) bool { return p != sentinel }), "short buffer changed")
			}
			got := vectors(n)
			for _, p := range out[:count] {
				got = append(got, vectors(p.length)...)
				got = append(got, laurent(&p)...)
			}
			return got, e
		}}
	}, 66)
}
