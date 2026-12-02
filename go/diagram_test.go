package knots

import (
	"errors"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

// Given oracle rows, when each invariant runs, then values and named errors match both routes.
func replayPort(t *testing.T, path string, functions func([]string) map[string]any, want int) {
	table, err := fixture.Read(path)
	require(t, err == nil, err)
	reports := make(map[string]replayReport)
	for _, row := range table.Rows {
		f, ok := functions(row)[row[0]]
		if !ok {
			continue
		}
		got, e := replayCall(t, row, f)
		value := strings.NewReplacer("true", "1", "false", "0").Replace(strings.Join(got, ";"))
		r := reports[row[0]]
		r.Rows++
		if row[5] != "-" {
			r.ErrorRows++
			require(t, errorOK(row[5], e) && (row[5] != "NoValue" || errors.As(e, new(*NoValueError))), row)
		} else {
			require(t, e == nil && value == row[6] && (row[7] == "-" || value == row[7]), []any{row, got, e})
		}
		reports[row[0]] = r
	}
	for name, report := range reports {
		want -= report.Rows
		t.Logf("%s rows=%d error_rows=%d", name, report.Rows, report.ErrorRows)
	}
	require(t, want == 0, reports)
}

func TestComponentCountWritheLinkingNumberReplay(t *testing.T) {
	replayPort(t, "../tests/fixtures/exact.tsv", func(r []string) map[string]any {
		return map[string]any{
			"component_count": ComponentCount, "writhe": Writhe,
			"linking_number": func(p *PdCode) (int32, error) {
				args := parse[[]int](t, "["+strings.ReplaceAll(r[4], ";", ",")+"]")
				return LinkingNumber(p, args[0], args[1])
			},
		}
	}, 352)
}
