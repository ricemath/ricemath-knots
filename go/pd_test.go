package knots

import (
	"strings"
	"testing"

	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

var trefoil = [][4]uint8{{4, 2, 5, 1}, {2, 6, 3, 5}, {6, 4, 1, 3}}

func TestPdCodeRolesTrefoilEdits(t *testing.T) {
	p, err := NewPdCode(trefoil)
	require(t, err == nil && p.CrossingCount() == 3 && p.EdgeCount() == 6 && p.ComponentCount() == 1, err)
	for e := uint8(0); e < 8; e++ {
		next, ok := p.NextEdge(e)
		comp, yes := p.ComponentOf(e)
		require(t, ok == (e > 0 && e <= 6) && yes == ok, e)
		if ok {
			require(t, next == e%6+1 && comp == 0, e)
		}
	}
	for _, i := range []int{-1, 0, 1, 2, 3, 64} {
		r, ok := p.Roles(i)
		sign, yes := p.Sign(i)
		require(t, ok == (i >= 0 && i < 3) && yes == ok, i)
		if ok {
			require(t, sign == 1 && r.Tuple() == trefoil[i] && r.Switched().Switched() == r, i)
		}
	}
	sw, err := p.Switched(1)
	require(t, err == nil, err)
	sign, _ := sw.Sign(1)
	back, err := sw.Switched(1)
	require(t, err == nil && sign == -1 && back == p, err)
	sm, extra, err := p.Smoothed(0)
	require(t, err == nil && sm.CrossingCount() == 2 && sm.ComponentCount() == 2 && extra == 0, err)
	kink, err := NewPdCode([][4]uint8{{1, 1, 2, 2}})
	require(t, err == nil, err)
	sm, extra, err = kink.Smoothed(0)
	require(t, err == nil && sm == PdCodeUnknot() && extra == 1, err)
	_, err = p.Switched(3)
	checkInput(t, err, "crossing")
	_, _, err = p.Smoothed(3)
	checkInput(t, err, "crossing")
	empty, err := PdCodeFromOriented(nil)
	require(t, err == nil && empty == PdCodeUnknot() && empty.ComponentCount() == 1, err)
}

func TestPdCodeRefusals(t *testing.T) {
	for _, c := range [][][4]uint8{{{1, 2, 3, 4}}, {{1, 1, 1, 2}}, {{2, 4, 5, 1}, {4, 6, 3, 5}, {6, 2, 1, 3}}, {{0, 1, 1, 2}}, make([][4]uint8, 65)} {
		_, err := NewPdCode(c)
		checkInput(t, err, "crossings")
	}
	for _, r := range [][]Roles{{{1, 1, 2, 3, true}}, {{0, 1, 1, 0, true}}, make([]Roles, 65)} {
		_, err := PdCodeFromOriented(r)
		checkInput(t, err, "roles")
	}
}

func TestPdCodeReplay(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	require(t, err == nil, err)
	refused := 0
	for _, r := range table.Rows {
		var crossings [][4]uint8
		if r[2] != "-" {
			for _, text := range strings.Split(r[2], ";") {
				var tuple [4]uint8
				for i, v := range integers(t, text, ",") {
					require(t, v >= 0 && v <= 255, text)
					tuple[i] = uint8(v)
				}
				crossings = append(crossings, tuple)
			}
		}
		p, err := NewPdCode(crossings)
		if r[5] == "InvalidInput:crossings" {
			checkInput(t, err, "crossings")
			refused++
			continue
		}
		require(t, err == nil, r[1])
		roles, sum := make([]Roles, p.CrossingCount()), 0
		for i := range roles {
			roles[i], _ = p.Roles(i)
			s, _ := p.Sign(i)
			sum += s
		}
		rebuilt, err := PdCodeFromOriented(roles)
		require(t, err == nil && rebuilt == p, r[1])
		if r[5] == "-" && (r[0] == "component_count" || r[0] == "writhe") {
			if r[0] == "component_count" {
				sum = p.ComponentCount()
			}
			require(t, sum == integers(t, r[6], ";")[0], r[1])
		}
	}
	require(t, len(table.Rows) > 0 && refused > 0, "empty replay")
	t.Logf("PdCode replay: %d rows, %d refused", len(table.Rows), refused)
}
