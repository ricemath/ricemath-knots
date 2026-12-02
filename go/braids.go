package knots

// BraidClosure joins final to initial strand edges, then relabels oriented roles.
// Edge labels are unitless. InvalidInputError names b if any position is untouched;
// oriented diagram construction can also return InvalidInputError for roles.
func BraidClosure(b *BraidWord) (PdCode, error) {
	var touched uint16
	for _, l := range b.Letters() {
		touched |= 3 << (max(int(l), -int(l)) - 1)
	}
	if touched != uint16((uint32(1)<<b.Strands())-1) {
		return PdCode{}, &InvalidInputError{"b", "every strand position must take part in a letter"}
	}
	var cur [16]uint8
	for p := range cur {
		cur[p] = uint8(p + 1)
	}
	fresh := cur[b.Strands()-1] + 1
	roles := make([]Roles, b.Len())
	for x, l := range b.Letters() {
		i := max(int(l), -int(l))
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
			for _, edge := range []*uint8{&roles[x].UnderOut, &roles[x].OverOut} {
				if *edge == last {
					*edge = uint8(p + 1)
				}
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
		sum += int32(l) / int32(max(l, -l))
	}
	return sum
}
