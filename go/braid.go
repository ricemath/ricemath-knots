package knots

// BraidWord stores sigma_i (positive) or its inverse (negative), in unitless generator indices; construct with NewBraidWord.
type BraidWord struct {
	strands int
	length  int
	letters [64]int8
}

// NewBraidWord checks 2..16 strands, then at most 64 letters, then 1 <= |letter| < strands; InvalidInputError identifies strands or letters.
func NewBraidWord(strands int, letters []int8) (BraidWord, error) {
	var w BraidWord
	if strands < 2 || strands > 16 {
		return w, &InvalidInputError{"strands", "must be in 2..=MAX_STRANDS"}
	}
	if len(letters) > 64 {
		return w, &InvalidInputError{"letters", "more than MAX_LETTERS letters"}
	}
	for _, l := range letters {
		v := int(l)
		if v < 0 {
			v = -v
		}
		if v == 0 || v >= strands {
			return w, &InvalidInputError{"letters", "each letter is +-1 ..= +-(strands - 1)"}
		}
	}
	w.strands = strands
	w.length = len(letters)
	copy(w.letters[:], letters)
	return w, nil
}

// Strands returns the unitless strand count; no errors.
func (w BraidWord) Strands() int { return w.strands }

// Letters returns a copy of the signed generator indices in order; no errors.
func (w BraidWord) Letters() []int8 { return w.letters[:w.length] }

// Len returns the unitless stored letter count, without cancellation; no errors.
func (w BraidWord) Len() int { return w.length }

// IsEmpty reports Len() == 0; no units or errors.
func (w BraidWord) IsEmpty() bool { return w.length == 0 }

// Inverse reverses and negates generator indices; no units or errors for a validated word.
func (w BraidWord) Inverse() BraidWord {
	out := w
	for i, l := range w.Letters() {
		out.letters[w.length-1-i] = -l
	}
	return out
}
