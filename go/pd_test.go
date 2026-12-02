package knots

import (
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-knots-rust/go/internal/fixture"
)

var trefoil = [][4]uint8{{4, 2, 5, 1}, {2, 6, 3, 5}, {6, 4, 1, 3}}

func TestPdCodeRolesTrefoil(t *testing.T) {
	p, err := NewPdCode(trefoil)
	if err != nil {
		t.Fatal(err)
	}
	next, ok := p.NextEdge(6)
	next2, ok2 := p.NextEdge(2)
	comp, ok3 := p.ComponentOf(6)
	if p.CrossingCount() != 3 || p.EdgeCount() != 6 || p.ComponentCount() != 1 || next != 1 || !ok || next2 != 3 || !ok2 || comp != 0 || !ok3 {
		t.Fatal("trefoil accessors")
	}
	for _, edge := range []uint8{0, 7, 255} {
		if _, ok := p.ComponentOf(edge); ok {
			t.Fatal("component bounds")
		}
		if _, ok := p.NextEdge(edge); ok {
			t.Fatal("edge bounds")
		}
	}
	for i := 0; i < 3; i++ {
		r, ok := p.Roles(i)
		sign, yes := p.Sign(i)
		if !ok || !yes || sign != 1 || r.Tuple() != trefoil[i] || r.Switched().Switched() != r {
			t.Fatal("roles")
		}
	}
}

func TestPdCodeEdits(t *testing.T) {
	p, err := NewPdCode(trefoil)
	if err != nil {
		t.Fatal(err)
	}
	sw, err := p.Switched(1)
	if err != nil {
		t.Fatal(err)
	}
	sign, _ := sw.Sign(1)
	back, err := sw.Switched(1)
	if err != nil || sign != -1 || back != p {
		t.Fatal("switch")
	}
	sm, extra, err := p.Smoothed(0)
	if err != nil || sm.CrossingCount() != 2 || sm.ComponentCount() != 2 || extra != 0 {
		t.Fatal("smooth", sm, extra, err)
	}
	kink, err := NewPdCode([][4]uint8{{1, 1, 2, 2}})
	if err != nil {
		t.Fatal(err)
	}
	sm, extra, err = kink.Smoothed(0)
	if err != nil || sm != PdCodeUnknot() || extra != 1 {
		t.Fatal("kink smoothing")
	}
	_, err = p.Switched(3)
	checkInput(t, err, "crossing")
	_, _, err = p.Smoothed(3)
	checkInput(t, err, "crossing")
}

func TestPdCodeBounds(t *testing.T) {
	p, err := NewPdCode(trefoil)
	if err != nil {
		t.Fatal(err)
	}
	for _, i := range []int{-1, 3, 64} {
		if _, ok := p.Roles(i); ok {
			t.Fatal("roles bounds")
		}
		if _, ok := p.Sign(i); ok {
			t.Fatal("sign bounds")
		}
	}
	empty, err := PdCodeFromOriented(nil)
	if err != nil || empty != PdCodeUnknot() || empty.ComponentCount() != 1 {
		t.Fatal("empty")
	}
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
	if err != nil {
		t.Fatal(err)
	}
	rows, refused := 0, 0
	for _, r := range table.Rows {
		crossings := pdFixture(t, r[2])
		p, err := NewPdCode(crossings)
		rows++
		if r[5] == "InvalidInput:crossings" {
			checkInput(t, err, "crossings")
			refused++
			continue
		}
		if err != nil {
			t.Fatalf("%s: %v", r[1], err)
		}
		roles := make([]Roles, p.CrossingCount())
		sum := 0
		for i := range roles {
			roles[i], _ = p.Roles(i)
			s, _ := p.Sign(i)
			sum += s
		}
		rebuilt, err := PdCodeFromOriented(roles)
		if err != nil || rebuilt != p {
			t.Fatalf("oriented %s: %v", r[1], err)
		}
		if r[5] == "-" && (r[0] == "component_count" || r[0] == "writhe") {
			got := sum
			if r[0] == "component_count" {
				got = p.ComponentCount()
			}
			if got != integers(t, r[6], ";")[0] {
				t.Fatalf("%s %s", r[0], r[1])
			}
		}
	}
	if rows != len(table.Rows) || refused == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("PdCode replay: %d rows, %d refused", rows, refused)
}

func pdFixture(t *testing.T, text string) [][4]uint8 {
	t.Helper()
	var crossings [][4]uint8
	if text == "-" {
		return crossings
	}
	for _, s := range strings.Split(text, ";") {
		var tuple [4]uint8
		for i, part := range strings.Split(s, ",") {
			v, err := strconv.ParseUint(part, 10, 8)
			if err != nil {
				t.Fatal(err)
			}
			tuple[i] = uint8(v)
		}
		crossings = append(crossings, tuple)
	}
	return crossings
}
