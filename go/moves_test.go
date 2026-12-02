package knots

import (
	"io/fs"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

// Given all generated move rows, when replayed, then diagrams, flags and circle counts agree.
func TestMirrorSeifertCircleCountIsAlternatingKinkCountRemoveKinksReplay(t *testing.T) {
	replayPort(t, "../tests/fixtures/exact.tsv", func([]string) map[string]any {
		return map[string]any{"mirror": Mirror, "seifert_circle_count": SeifertCircleCount, "is_alternating": IsAlternating}
	}, 216)
	replayPort(t, "../tests/data/kinks.tsv", func([]string) map[string]any {
		return map[string]any{"kink_count": KinkCount, "remove_kinks": func(p *PdCode) ([]string, error) {
			v, n, e := RemoveKinks(p)
			return append(pd(v), vectors(n)...), e
		}}
	}, 46)
}

// Given braid closures, when moves run, then mirror, writhe, linking and circle identities hold.
func TestMirrorSeifertCircleCountRemoveKinksProperties(t *testing.T) {
	for _, tc := range []struct {
		n    int
		word []int8
	}{{2, []int8{1}}, {2, []int8{1, 1}}, {2, []int8{1, 1, 1}}, {2, []int8{1, 1, 1, 1}}, {3, []int8{1, -2, 1, -2}}, {4, []int8{1, 2, 3, 1, 2, 3}}} {
		p := coloringClosure(t, tc.n, tc.word)
		m := Mirror(&p)
		require(t, Mirror(&m) == p && Writhe(&m) == -Writhe(&p) && ComponentCount(&m) == ComponentCount(&p), p)
		require(t, SeifertCircleCount(&p) == tc.n, p)
		for j := range tc.word {
			tc.word[j] = -tc.word[j]
		}
		require(t, coloringClosure(t, tc.n, tc.word) == m, p)
		q, n, e := RemoveKinks(&p)
		require(t, e == nil && KinkCount(&q) == 0, e)
		r, extra, e := RemoveKinks(&q)
		require(t, e == nil && r == q && extra == 0 && n == 0, e)
		for i := 0; i < ComponentCount(&p); i++ {
			for j := i + 1; j < ComponentCount(&p); j++ {
				lk, e := LinkingNumber(&p, i, j)
				require(t, e == nil, e)
				mlk, e := LinkingNumber(&m, i, j)
				require(t, e == nil && mlk == -lk, e)
			}
		}
	}
}

// Given alternating torus and mixed words and a nonalternating positive word, when tested, then flags agree.
func TestIsAlternatingClosures(t *testing.T) {
	for k := 1; k <= 5; k++ {
		positive := make([]int8, k)
		alternating := make([]int8, 0, 2*k)
		for i := range positive {
			positive[i] = 1
			alternating = append(alternating, 1, -2)
		}
		p := coloringClosure(t, 2, positive)
		q := coloringClosure(t, 3, alternating)
		require(t, IsAlternating(&p) && IsAlternating(&q), k)
	}
	p := coloringClosure(t, 3, []int8{1, 2, 1, 2, 1, 2, 1, 2})
	require(t, !IsAlternating(&p), p)
}

// Given the empty code, when each move runs, then its unknot conventions hold.
func TestMirrorSeifertCircleCountIsAlternatingKinkCountRemoveKinksUnknotCode(t *testing.T) {
	p := PdCodeUnknot()
	require(t, Mirror(&p) == p && SeifertCircleCount(&p) == 1 && IsAlternating(&p) && KinkCount(&p) == 0, p)
	q, n, e := RemoveKinks(&p)
	require(t, e == nil && q == p && n == 0, e)
}

// Given the public Rust modules, when their top-level functions are read, then exactly the Go map is present.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"alexander_polynomial": AlexanderPolynomial, "conway_polynomial": ConwayPolynomial, "knot_determinant": KnotDeterminant, "arf_invariant": ArfInvariant,
		"kauffman_bracket": KauffmanBracket, "jones_polynomial": JonesPolynomial, "all_a_state_circles": AllAStateCircles, "all_b_state_circles": AllBStateCircles, "is_plus_adequate": IsPlusAdequate, "is_minus_adequate": IsMinusAdequate,
		"braid_closure": BraidClosure, "exponent_sum": ExponentSum,
		"fox_coloring_count": FoxColoringCount, "is_tricolorable": IsTricolorable, "fox_coloring_count_mod": FoxColoringCountMod, "is_fox_colorable": IsFoxColorable,
		"handle_reduce": HandleReduce, "is_trivial_braid": IsTrivialBraid, "braids_equal": BraidsEqual, "sigma_compare": SigmaCompare, "burau_matrix": BurauMatrix,
		"component_count": ComponentCount, "writhe": Writhe, "linking_number": LinkingNumber,
		"homfly_polynomial": HomflyPolynomial, "braid_index_lower_bound": BraidIndexLowerBound,
		"mirror": Mirror, "seifert_circle_count": SeifertCircleCount, "is_alternating": IsAlternating, "kink_count": KinkCount, "remove_kinks": RemoveKinks,
	}
	names := make(map[string]bool)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)\(`)
	for _, module := range []string{"alexander", "bracket", "braids", "colorings", "dehornoy", "diagram", "homfly", "moves"} {
		source, e := fs.ReadFile(os.DirFS("../src"), module+".rs")
		require(t, e == nil, e)
		for _, match := range pattern.FindAllStringSubmatch(strings.SplitN(string(source), "#[cfg(test)]", 2)[0], -1) {
			names[match[1]] = true
		}
	}
	require(t, len(names) == 31 && len(ports) == len(names), names)
	for name, f := range ports {
		require(t, names[name] && reflect.TypeOf(f).Kind() == reflect.Func, name)
	}
}
