package knots

import (
	"strings"
	"testing"
)

// Given diagram oracle rows, when invariants run, then values and invalid argument names agree.
func TestComponentCountWritheLinkingNumberReplay(t *testing.T) {
	for name, count := range map[string]int{"component_count": 72, "writhe": 72, "linking_number": 208} {
		rows, errs := 0, 0
		replay(t, func(r []string) {
			if r[0] != name {
				return
			}
			rows++
			p, e := rowPD(t, r[2])
			var got []string
			if e == nil {
				switch name {
				case "component_count":
					got = vectors(ComponentCount(&p))
				case "writhe":
					got = vectors(Writhe(&p))
				case "linking_number":
					args := parse[[]int](t, "["+strings.ReplaceAll(r[4], ";", ",")+"]")
					var v int32
					v, e = LinkingNumber(&p, args[0], args[1])
					got = vectors(v)
				}
			}
			if e != nil {
				errs++
			}
			rowResult(t, r, got, e)
		})
		require(t, rows == count, rows)
		t.Logf("%s rows=%d error_rows=%d", name, rows, errs)
	}
}

// Given crossing changes and torus links, when invariants run, then signs, symmetry and linking sums agree.
func TestComponentCountCrossingChangesAndTorusLinks(t *testing.T) {
	for _, tc := range []struct {
		n int
		w []int8
	}{{2, []int8{1, 1, 1}}, {3, []int8{1, 1, 2, 2}}, {3, []int8{1, -2, 1, -2, 1, -2}}} {
		p := testClosure(t, tc.n, tc.w)
		all := p
		for x := 0; x < p.CrossingCount(); x++ {
			s, e := p.Switched(x)
			require(t, e == nil, e)
			sign, _ := p.Sign(x)
			delta := int32(2)
			if sign < 0 {
				delta = -2
			}
			require(t, Writhe(&s) == Writhe(&p)-delta, "switch writhe")
			back, e := s.Switched(x)
			require(t, e == nil && back == p, e)
			all, e = all.Switched(x)
			require(t, e == nil, e)
		}
		require(t, Writhe(&all) == -Writhe(&p), "mirror writhe")
		for i := 0; i < ComponentCount(&p); i++ {
			for j := 0; j < ComponentCount(&p); j++ {
				if i == j {
					continue
				}
				v, e := LinkingNumber(&p, i, j)
				require(t, e == nil, e)
				r, e := LinkingNumber(&p, j, i)
				require(t, e == nil && r == v, e)
				m, e := LinkingNumber(&all, i, j)
				require(t, e == nil && m == -v, e)
			}
		}
	}
	for k := 1; k <= 8; k++ {
		w := make([]int8, 2*k)
		for i := range w {
			w[i] = 1
		}
		p := testClosure(t, 2, w)
		lk, e := LinkingNumber(&p, 0, 1)
		require(t, e == nil && lk == int32(k) && ComponentCount(&p) == 2 && Writhe(&p) == int32(2*k), e)
	}
}

// Given oriented smoothing and relabelling, when reconstructed, then components change by one and codes agree.
func TestComponentCountSmoothingAndRelabelling(t *testing.T) {
	for _, tc := range []struct {
		n int
		w []int8
	}{{2, []int8{1, 1, 1, 1, 1}}, {3, []int8{1, -2, 1, -2}}, {4, []int8{1, 1, 2, 2, 3, 3}}} {
		p := testClosure(t, tc.n, tc.w)
		roles := make([]Roles, p.CrossingCount())
		for x := range roles {
			roles[x], _ = p.Roles(x)
		}
		rebuilt, e := PdCodeFromOriented(roles)
		require(t, e == nil && rebuilt == p, e)
		rebuilt, e = NewPdCode(p.Crossings())
		require(t, e == nil && rebuilt == p, e)
		for x := 0; x < p.CrossingCount(); x++ {
			s, extra, e := p.Smoothed(x)
			require(t, e == nil, e)
			difference := ComponentCount(&s) + extra - ComponentCount(&p)
			require(t, (difference == 1 || difference == -1) && s.CrossingCount()+1 == p.CrossingCount(), "smoothing")
		}
	}
}
