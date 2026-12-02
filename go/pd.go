package knots

// Roles describes oriented strands by unitless edge ids; Tuple does not validate ids.
type Roles struct {
	// UnderIn is the incoming under edge id (unitless, unchecked until construction).
	UnderIn uint8
	// UnderOut is the outgoing under edge id (unitless, unchecked until construction).
	UnderOut uint8
	// OverIn is the incoming over edge id (unitless, unchecked until construction).
	OverIn uint8
	// OverOut is the outgoing over edge id (unitless, unchecked until construction).
	OverOut uint8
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
	crossings [64][4]uint8
	count     int
	positive  uint64
	starts    [129]bool
}

// PdCodeUnknot returns one circle with zero crossings and edges; no errors.
func PdCodeUnknot() PdCode            { return PdCode{} }
func pdBad(name, reason string) error { return &InvalidInputError{name, reason} }

type pdOccurrences [129][2]int

func pdOcc(cr [][4]uint8) (pdOccurrences, error) {
	var occ pdOccurrences
	for i := range occ {
		occ[i] = [2]int{-1, -1}
	}
	for x, t := range cr {
		for p, e := range t {
			if e == 0 || int(e) > 2*len(cr) {
				return occ, pdBad("crossings", "a label is outside 1..=2n")
			}
			switch {
			case occ[e][0] == -1:
				occ[e][0] = int(4*x) + p
			case occ[e][1] == -1:
				occ[e][1] = int(4*x) + p
			default:
				return occ, pdBad("crossings", "a label appears more than twice")
			}
		}
	}
	for _, o := range occ[1 : int(2*len(cr))+1] {
		if o[1] == -1 {
			return occ, pdBad("crossings", "a label appears once")
		}
	}
	return occ, nil
}

func (o *pdOccurrences) other(e uint8, d int) int {
	if o[e][0] == d {
		return o[e][1]
	}
	return o[e][0]
}
func pdLabel(cr [][4]uint8, d int) uint8 { return cr[d/4][d%4] }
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

func pdDirection(cr [][4]uint8, o *pdOccurrences, m uint8, h0 int) (bool, error) {
	e, h, k := m, h0, 1
	for {
		tail := o.other(e, h)
		if h%4 == 2 || tail%4 == 0 {
			return false, nil
		}
		nt := int(4*(h/4)) + (h%4+2)%4
		e2 := pdLabel(cr, nt)
		h2 := o.other(e2, nt)
		if e2 == m {
			if k == 1 {
				return false, pdBad("crossings", "a component has one edge")
			}
			return h2 == h0, nil
		}
		if int(e2) != int(e)+1 || k > 2*len(cr) {
			return false, nil
		}
		e, h, k = e2, h2, k+1
	}
}

// NewPdCode checks count, label occurrences, planarity, then unique orientation; errors identify crossings. Labels are unitless and increase along components.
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
	var head [129]int
	for i := range head {
		head[i] = -1
	}
	for m := 1; m <= 2*len(crossings); m++ {
		if head[m] != -1 {
			continue
		}
		pd.starts[m] = true
		a, err := pdDirection(crossings, &occ, uint8(m), occ[m][0])
		if err != nil {
			return PdCode{}, err
		}
		b, err := pdDirection(crossings, &occ, uint8(m), occ[m][1])
		if err != nil {
			return PdCode{}, err
		}
		if a == b {
			return PdCode{}, pdBad("crossings", "the orientation of a component is not defined by the labels and the under passes")
		}
		h := occ[m][0]
		if b {
			h = occ[m][1]
		}
		for e := uint8(m); head[e] == -1; {
			head[e] = h
			nt := int(4*(h/4)) + (h%4+2)%4
			e = pdLabel(crossings, nt)
			h = occ.other(e, nt)
		}
	}
	for x, t := range crossings {
		pd.crossings[x] = t
		if head[t[3]] == int(4*x)+3 {
			pd.positive |= 1 << x
		}
	}
	pd.count = len(crossings)
	return pd, nil
}

func pdSuccessors(roles []Roles) ([256]uint8, error) {
	var next [256]uint8
	var outs [256]bool
	for _, r := range roles {
		for _, pair := range [2][2]uint8{{r.UnderIn, r.UnderOut}, {r.OverIn, r.OverOut}} {
			i, o := pair[0], pair[1]
			if i == 0 || o == 0 || next[i] != 0 || outs[o] {
				return next, pdBad("roles", "each id must be nonzero, once incoming and once outgoing")
			}
			next[i] = o
			outs[o] = true
		}
	}
	for i, n := range next {
		if (n != 0) != outs[i] {
			return next, pdBad("roles", "each id must be nonzero, once incoming and once outgoing")
		}
	}
	return next, nil
}

// PdCodeFromOriented validates each id 1..255 once incoming/outgoing and planarity; errors identify roles. Components start at their smallest old id, then receive labels 1..2n.
func PdCodeFromOriented(roles []Roles) (PdCode, error) {
	pd := PdCodeUnknot()
	if len(roles) > 64 {
		return pd, pdBad("roles", "more than MAX_CROSSINGS crossings")
	}
	next, err := pdSuccessors(roles)
	if err != nil {
		return pd, err
	}
	var labels [256]uint8
	label := uint8(1)
	for id := 1; id < 256; id++ {
		if next[id] == 0 || labels[id] != 0 {
			continue
		}
		pd.starts[label] = true
		for e := uint8(id); labels[e] == 0; e = next[e] {
			labels[e] = label
			label++
		}
	}
	for x, r := range roles {
		pd.crossings[x] = (Roles{labels[r.UnderIn], labels[r.UnderOut], labels[r.OverIn], labels[r.OverOut], r.Positive}).Tuple()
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
func (pd PdCode) Crossings() [][4]uint8 { return pd.crossings[:pd.count] }

// CrossingCount returns n, a unitless count; no errors.
func (pd PdCode) CrossingCount() int { return pd.count }

// EdgeCount returns 2n, the largest unitless label; no errors.
func (pd PdCode) EdgeCount() int { return 2 * pd.count }

// ComponentCount counts component starts, or one for the unknot; no units or errors.
func (pd PdCode) ComponentCount() int {
	n := 0
	for _, s := range pd.starts {
		if s {
			n++
		}
	}
	if pd.count == 0 {
		return 1
	}
	return n
}

// ComponentOf returns the zero-based component of an edge label; false outside 1..2n.
func (pd PdCode) ComponentOf(edge uint8) (int, bool) {
	if edge == 0 || int(edge) > pd.EdgeCount() {
		return 0, false
	}
	n := -1
	for _, s := range pd.starts[1 : int(edge)+1] {
		if s {
			n++
		}
	}
	return n, true
}

// NextEdge returns edge+1 or the component's first label at its end; false outside 1..2n. Labels have no units.
func (pd PdCode) NextEdge(edge uint8) (uint8, bool) {
	if edge == 0 || int(edge) > pd.EdgeCount() {
		return 0, false
	}
	if int(edge) < pd.EdgeCount() && !pd.starts[int(edge)+1] {
		return edge + 1, true
	}
	for !pd.starts[edge] {
		edge--
	}
	return edge, true
}

// Roles returns the oriented crossing at a zero-based index; false outside 0..n-1. Edge ids have no units.
func (pd PdCode) Roles(crossing int) (Roles, bool) {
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
func (pd PdCode) Sign(crossing int) (int, bool) {
	r, ok := pd.Roles(crossing)
	if !ok {
		return 0, false
	}
	if r.Positive {
		return 1, true
	}
	return -1, true
}

// Switched swaps over/under and negates one sign, preserving labels; InvalidInputError identifies crossing outside 0..n-1. No physical units.
func (pd PdCode) Switched(crossing int) (PdCode, error) {
	r, ok := pd.Roles(crossing)
	if !ok {
		return PdCode{}, pdBad("crossing", "must be below the crossing count")
	}
	pd.crossings[crossing] = r.Switched().Tuple()
	pd.positive ^= 1 << crossing
	return pd, nil
}

func pdSubstitute(roles []Roles, old, newID uint8) {
	for i := range roles {
		r := &roles[i]
		for _, e := range []*uint8{&r.UnderIn, &r.UnderOut, &r.OverIn, &r.OverOut} {
			if *e == old {
				*e = newID
			}
		}
	}
}

// Smoothed joins incoming under to outgoing over and incoming over to outgoing under; returns relabelled diagram and extra circles (unitless). InvalidInputError identifies crossing outside 0..n-1.
func (pd PdCode) Smoothed(crossing int) (PdCode, int, error) {
	r, ok := pd.Roles(crossing)
	if !ok {
		return PdCode{}, 0, pdBad("crossing", "must be below the crossing count")
	}
	var rest [64]Roles
	m := 0
	for x := 0; x < pd.count; x++ {
		if x != crossing {
			rest[m], _ = pd.Roles(x)
			m++
		}
	}
	roles := rest[:m]
	oi, uo, loops := r.OverIn, r.UnderOut, 0
	if r.UnderIn == r.OverOut {
		loops++
	} else {
		pdSubstitute(roles, r.OverOut, r.UnderIn)
		if oi == r.OverOut {
			oi = r.UnderIn
		}
		if uo == r.OverOut {
			uo = r.UnderIn
		}
	}
	if oi == uo {
		loops++
	} else {
		pdSubstitute(roles, uo, oi)
	}
	if m == 0 {
		if loops > 0 {
			loops--
		}
		return PdCodeUnknot(), loops, nil
	}
	out, err := PdCodeFromOriented(roles)
	return out, loops, err
}
