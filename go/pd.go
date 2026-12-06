package knots

// Roles describes oriented strands by unitless edge ids; Tuple does not validate ids.
type Roles struct {
	// UnderIn, UnderOut, OverIn and OverOut are unitless incoming/outgoing edge ids, checked by constructors.
	UnderIn, UnderOut, OverIn, OverOut uint8
	// Positive selects the unitless sign +1 rather than -1; no errors.
	Positive bool
}

// Tuple returns [under-in, over-out, under-out, over-in] for positive crossings, swapping over positions for negative; no errors.
func (r Roles) Tuple() [4]uint8 {
	if r.Positive {
		return [4]uint8{r.UnderIn, r.OverOut, r.UnderOut, r.OverIn}
	}
	return [4]uint8{r.UnderIn, r.OverIn, r.UnderOut, r.OverOut}
}

// Switched exchanges under and over roles and negates the sign; no units or errors.
func (r Roles) Switched() Roles {
	return Roles{r.OverIn, r.OverOut, r.UnderIn, r.UnderOut, !r.Positive}
}

// PdCode stores n <= 64 planar crossings with consecutive oriented edge labels 1..2n; construct with NewPdCode or PdCodeFromOriented.
type PdCode struct {
	crossings  [64][4]uint8
	count      int
	positive   uint64
	components [256]uint8
}

// PdCodeUnknot returns one circle with zero crossings and edges; no errors.
func PdCodeUnknot() PdCode            { return PdCode{} }
func pdBad(name, reason string) error { return &InvalidInputError{name, reason} }

type pdOccurrences [129][2]int

func pdOcc(cr [][4]uint8) (pdOccurrences, error) {
	var occ pdOccurrences
	var counts [129]int
	for x, t := range cr {
		for p, e := range t {
			switch {
			case e == 0 || int(e) > 2*len(cr):
				return occ, pdBad("crossings", "a label is outside 1..=2n")
			case counts[e] == 2:
				return occ, pdBad("crossings", "a label appears more than twice")
			}
			occ[e][counts[e]] = int(4*x) + p
			counts[e]++
		}
	}
	return occ, nil
}
func (o *pdOccurrences) other(e uint8, d int) int { return o[e][0] ^ o[e][1] ^ d }
func pdLabel(cr [][4]uint8, d int) uint8          { return cr[d/4][d%4] }
func pdPlanar(cr [][4]uint8, o *pdOccurrences) bool {
	var seen [256]bool
	faces := 0
	for start := 0; start < 4*len(cr); start++ {
		if seen[start] {
			continue
		}
		faces++
		for d := start; !seen[d]; {
			seen[d] = true
			other := o.other(pdLabel(cr, d), d)
			d = int(4*(other/4)) + (other%4+1)%4
		}
	}
	var visited [64]bool
	pieces := 0
	var walk func(int)
	walk = func(x int) {
		if visited[x] {
			return
		}
		visited[x] = true
		for p, e := range cr[x] {
			walk(o.other(e, int(4*x)+p) / 4)
		}
	}
	for x := range cr {
		if !visited[x] {
			pieces++
			walk(x)
		}
	}
	return faces == int(2*pieces)+len(cr)
}

// pdDirection follows consecutive labels and requires each under pass to enter at a.
func pdDirection(cr [][4]uint8, occ *pdOccurrences, m uint8, h int) ([]int, error) {
	var path []int
	for e := m; h%4 != 2 && occ.other(e, h)%4 != 0; {
		path = append(path, h)
		tail := h ^ 2
		e2 := pdLabel(cr, tail)
		h = occ.other(e2, tail)
		if e2 == m {
			if len(path) == 1 {
				return nil, pdBad("crossings", "a component has one edge")
			}
			if h == path[0] {
				return path, nil
			}
			return nil, nil
		}
		if int(e2) != int(e)+1 || len(path) > 2*len(cr) {
			break
		}
		e = e2
	}
	return nil, nil
}

// NewPdCode checks count, occurrences, planarity, then unique orientation; InvalidInputError identifies crossings. Labels are unitless and increase along components.
func NewPdCode(crossings [][4]uint8) (PdCode, error) {
	pd := PdCodeUnknot()
	if len(crossings) > 64 {
		return pd, pdBad("crossings", "more than MAX_CROSSINGS crossings")
	}
	occ, err := pdOcc(crossings)
	if err != nil {
		return pd, err
	}
	if !pdPlanar(crossings, &occ) {
		return pd, pdBad("crossings", "the diagram is not planar")
	}
	var component uint8
	for m := 1; m <= 2*len(crossings); {
		var paths [2][]int
		for i, h := range occ[m] {
			paths[i], err = pdDirection(crossings, &occ, uint8(m), h)
			if err != nil {
				return PdCode{}, err
			}
		}
		if (paths[0] == nil) == (paths[1] == nil) {
			return PdCode{}, pdBad("crossings", "the orientation of a component is not defined by the labels and the under passes")
		}
		component++
		for _, h := range append(paths[0], paths[1]...) {
			pd.components[m] = component
			if h%4 == 3 {
				pd.positive |= 1 << (h / 4)
			}
			m++
		}
	}
	copy(pd.crossings[:], crossings)
	pd.count = len(crossings)
	return pd, nil
}

// PdCodeFromOriented validates each id 1..255 once incoming/outgoing and planarity; errors identify roles. Components start at their smallest old id, then receive labels 1..2n.
func PdCodeFromOriented(roles []Roles) (PdCode, error) {
	pd := PdCodeUnknot()
	if len(roles) > 64 {
		return pd, pdBad("roles", "more than MAX_CROSSINGS crossings")
	}
	var next [256]uint8
	var ins, outs [256]bool
	for _, r := range roles {
		for _, pair := range [2][2]uint8{{r.UnderIn, r.UnderOut}, {r.OverIn, r.OverOut}} {
			i, o := pair[0], pair[1]
			if i == 0 || o == 0 || next[i] != 0 || outs[o] {
				return pd, pdBad("roles", "each id must be nonzero, once incoming and once outgoing")
			}
			next[i], ins[i], outs[o] = o, true, true
		}
	}
	if ins != outs {
		return pd, pdBad("roles", "each id must be nonzero, once incoming and once outgoing")
	}
	var labels [256]uint8
	label, component := uint8(1), uint8(0)
	for id := 1; id < 256; id++ {
		if next[id] == 0 || labels[id] != 0 {
			continue
		}
		component++
		for e := uint8(id); labels[e] == 0; e = next[e] {
			labels[e] = label
			pd.components[label] = component
			label++
		}
	}
	for x, r := range roles {
		pd.crossings[x] = pdRelabel(r, &labels).Tuple()
		if r.Positive {
			pd.positive |= 1 << x
		}
	}
	pd.count = len(roles)
	occ, err := pdOcc(pd.Crossings())
	if err != nil {
		return PdCode{}, pdBad("roles", "labels")
	}
	if !pdPlanar(pd.Crossings(), &occ) {
		return PdCode{}, pdBad("roles", "the diagram is not planar")
	}
	return pd, nil
}

// Crossings returns an independent copy of the n unitless [a,b,c,d] tuples; no errors.
func (pd *PdCode) Crossings() [][4]uint8 {
	crossings := pd.crossings
	return crossings[:pd.count]
}

// CrossingCount returns n, a unitless count; no errors.
func (pd *PdCode) CrossingCount() int { return pd.count }

// EdgeCount returns 2n, the largest unitless label; no errors.
func (pd *PdCode) EdgeCount() int { return 2 * pd.count }

// ComponentCount counts component starts, or one for the unknot; no units or errors.
func (pd *PdCode) ComponentCount() int { return max(1, int(pd.components[pd.EdgeCount()])) }

// ComponentOf returns the zero-based component of an edge label; false outside 1..2n.
func (pd *PdCode) ComponentOf(edge uint8) (int, bool) {
	return int(pd.components[edge]) - 1, pd.components[edge] != 0
}

// NextEdge returns edge+1 or the component's first label at its end; false outside 1..2n. Labels have no units.
func (pd *PdCode) NextEdge(edge uint8) (uint8, bool) {
	c := pd.components[edge]
	if c == 0 {
		return 0, false
	}
	if pd.components[edge+1] == c {
		return edge + 1, true
	}
	for pd.components[edge-1] == c {
		edge--
	}
	return edge, true
}

// Roles returns the oriented crossing at a zero-based index; false outside 0..n-1. Edge ids have no units.
func (pd *PdCode) Roles(crossing int) (Roles, bool) {
	if crossing < 0 || crossing >= pd.count {
		return Roles{}, false
	}
	t := pd.crossings[crossing]
	r := Roles{t[0], t[2], t[1], t[3], pd.positive&(1<<crossing) != 0}
	if r.Positive {
		r.OverIn, r.OverOut = t[3], t[1]
	}
	return r, true
}

// Sign returns the unitless crossing sign +1 or -1; false outside 0..n-1.
func (pd *PdCode) Sign(crossing int) (int, bool) {
	if crossing < 0 || crossing >= pd.count {
		return 0, false
	}
	return 2*int((pd.positive>>crossing)&1) - 1, true
}

// Switched swaps over/under and negates one sign, preserving labels; InvalidInputError identifies crossing outside 0..n-1. No physical units.
func (pd *PdCode) Switched(crossing int) (PdCode, error) {
	r, ok := pd.Roles(crossing)
	if !ok {
		return PdCode{}, pdBad("crossing", "must be below the crossing count")
	}
	out := *pd
	out.crossings[crossing] = r.Switched().Tuple()
	out.positive ^= 1 << crossing
	return out, nil
}

// Smoothed joins incoming under to outgoing over and incoming over to outgoing under; returns relabelled diagram and extra circles (unitless). InvalidInputError identifies crossing outside 0..n-1.
func (pd *PdCode) Smoothed(crossing int) (PdCode, int, error) {
	r, ok := pd.Roles(crossing)
	if !ok {
		return PdCode{}, 0, pdBad("crossing", "must be below the crossing count")
	}
	var labels [256]uint8
	for i := range labels {
		labels[i] = uint8(i)
	}
	loops := 0
	for _, pair := range [2][2]uint8{{r.UnderIn, r.OverOut}, {r.OverIn, r.UnderOut}} {
		a, b := labels[pair[0]], labels[pair[1]]
		if a == b {
			loops++
		} else {
			for i, v := range labels {
				if v == b {
					labels[i] = a
				}
			}
		}
	}
	rest := make([]Roles, 0, pd.count-1)
	for x := 0; x < pd.count; x++ {
		if x != crossing {
			rx, _ := pd.Roles(x)
			rest = append(rest, pdRelabel(rx, &labels))
		}
	}
	if len(rest) == 0 {
		return PdCodeUnknot(), max(0, loops-1), nil
	}
	out, err := PdCodeFromOriented(rest)
	return out, loops, err
}

func pdRelabel(r Roles, labels *[256]uint8) Roles {
	return Roles{labels[r.UnderIn], labels[r.UnderOut], labels[r.OverIn], labels[r.OverOut], r.Positive}
}
