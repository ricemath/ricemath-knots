package knots

import (
	"strings"
	"testing"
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
}

func TestPdCodeEdits(t *testing.T) {
	p, err := NewPdCode(trefoil)
	require(t, err == nil, err)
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

func TestPdCodeOrientedLabels(t *testing.T) {
	r := Roles{255, 200, 200, 255, true}
	p, err := PdCodeFromOriented([]Roles{r})
	require(t, err == nil && p.CrossingCount() == 1 && p.ComponentCount() == 1, err)
	require(t, p.Crossings()[0] == [4]uint8{2, 2, 1, 1}, p.Crossings())
	tuples := p.Crossings()
	tuples[0][0] = 0
	require(t, p.Crossings()[0][0] == 2, "Crossings aliases stored tuples")
	for _, edge := range []uint8{0, 3, 128, 255} {
		_, ok := p.NextEdge(edge)
		_, component := p.ComponentOf(edge)
		require(t, !ok && !component, edge)
	}
}

func TestPdCodeReplay(t *testing.T) {
	replay(t, func(r []string) {
		text := "[]"
		if r[2] != "-" {
			text = "[[" + strings.ReplaceAll(r[2], ";", "],[") + "]]"
		}
		p, err := NewPdCode(parse[[][4]uint8](t, text))
		if r[5] == "InvalidInput:crossings" {
			checkInput(t, err, "crossings")
			return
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
			require(t, sum == parse[int](t, r[6]), r[1])
		}
	})
}
