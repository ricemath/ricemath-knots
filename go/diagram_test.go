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
