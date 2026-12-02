package knots

// BraidClosure joins final to initial strand edges, then relabels oriented roles.
// Edge labels are unitless. InvalidInputError names b if any position is untouched;
// oriented diagram construction can also return InvalidInputError for roles.
func BraidClosure(b *BraidWord) (PdCode, error) {
	var touched [16]bool
	for _, l := range b.Letters() {
		i := int(l)
		if i < 0 {
			i = -i
		}
		touched[i-1], touched[i] = true, true
	}
	for _, v := range touched[:b.Strands()] {
		if !v {
			return PdCode{}, &InvalidInputError{"b", "every strand position must take part in a letter"}
		}
	}
	var cur [16]uint8
	for p := range cur {
		cur[p] = uint8(p + 1)
	}
	first := cur
	fresh := cur[b.Strands()-1] + 1
	roles := make([]Roles, b.Len())
	for x, l := range b.Letters() {
		i := int(l)
		if i < 0 {
			i = -i
		}
		i--
		aIn, bIn := cur[i], cur[i+1]
		aOut, bOut := fresh, fresh+1
		fresh += 2
		cur[i+1], cur[i] = aOut, bOut
		if l > 0 {
			roles[x] = Roles{bIn, bOut, aIn, aOut, true}
		} else {
			roles[x] = Roles{aIn, aOut, bIn, bOut, false}
		}
	}
	for p, last := range cur[:b.Strands()] {
		for x := range roles {
			if roles[x].UnderOut == last {
				roles[x].UnderOut = first[p]
			}
			if roles[x].OverOut == last {
				roles[x].OverOut = first[p]
			}
		}
	}
	return PdCodeFromOriented(roles)
}

// ExponentSum returns positive minus negative letter count, the unitless closure writhe.
// Validated words give -64..64, including zero for empty words; no errors.
func ExponentSum(b *BraidWord) int32 {
	var sum int32
	for _, l := range b.Letters() {
		if l > 0 {
			sum++
		} else {
			sum--
		}
	}
	return sum
}
