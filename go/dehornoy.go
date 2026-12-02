package knots

// MaxWorkLetters is the unitless work-word capacity for handle reduction.
const MaxWorkLetters = 4096

func braidAbs(l int8) int8 { return max(l, -l) }
func findHandle(w []int8) (int, int, bool) {
	for k, l := range w {
		i := braidAbs(l)
		for j := k - 1; j >= 0; j-- {
			a := braidAbs(w[j])
			if a == i || a+1 == i {
				if w[j] == -l {
					return j, k, true
				}
				break
			}
		}
	}
	return 0, 0, false
}

func reduceWords(x, y []int8) ([]int8, error) {
	w := make([]int8, len(x)+len(y))
	copy(w, x)
	copy(w[len(x):], y)
	for {
		j, k, ok := findHandle(w)
		if !ok {
			return w, nil
		}
		i := braidAbs(w[j])
		e := w[j] / i
		next := make([]int8, 0, min(MaxWorkLetters, len(w)*3))
		next = append(next, w[:j]...)
		for _, l := range w[j+1 : k] {
			if braidAbs(l) == i+1 {
				next = append(next, -e*(i+1), (l/braidAbs(l))*i, e*(i+1))
			} else {
				next = append(next, l)
			}
			if len(next) > MaxWorkLetters {
				return nil, workWordError()
			}
		}
		next = append(next, w[k+1:]...)
		if len(next) > MaxWorkLetters {
			return nil, workWordError()
		}
		w = next
	}
}
func workWordError() error { return &NoValueError{"the work word passes MAX_WORK_LETTERS letters"} }

// HandleReduce applies earliest-ending handle substitutions, returning a word on b's strands (unitless).
// NoValueError reports work above 4096 letters or a reduced result above 64 letters.
func HandleReduce(b *BraidWord) (BraidWord, error) {
	w, e := reduceWords(b.Letters(), nil)
	if e != nil {
		return BraidWord{}, e
	}
	if len(w) > 64 {
		return BraidWord{}, &NoValueError{"the reduced word has more than MAX_LETTERS letters"}
	}
	return NewBraidWord(b.Strands(), w)
}

// IsTrivialBraid tests whether handle reduction is empty, dimensionless; NoValueError reports work capacity.
func IsTrivialBraid(b *BraidWord) (bool, error) {
	w, e := reduceWords(b.Letters(), nil)
	return len(w) == 0, e
}

func braidQuotient(a, b *BraidWord) ([]int8, error) {
	if a.Strands() != b.Strands() {
		return nil, &InvalidInputError{"b", "must have the strands of a"}
	}
	inverse := a.Inverse()
	return reduceWords(inverse.Letters(), b.Letters())
}

// BraidsEqual tests whether a^-1*b reduces to empty, dimensionless.
// InvalidInputError names b for differing strands; NoValueError reports work capacity.
func BraidsEqual(a, b *BraidWord) (bool, error) { w, e := braidQuotient(a, b); return len(w) == 0, e }

// SigmaCompare returns -1, 0 or 1 in the Dehornoy order, from the least-index sign of reduced a^-1*b.
// The result is dimensionless; InvalidInputError names b for differing strands, NoValueError reports capacity.
func SigmaCompare(a, b *BraidWord) (int, error) {
	w, e := braidQuotient(a, b)
	if e != nil {
		return 0, e
	}
	low, sign := int8(127), 0
	for _, l := range w {
		if braidAbs(l) < low {
			low = braidAbs(l)
			sign = -int(l / low)
		}
	}
	return sign, nil
}

// BurauMatrix writes the unitless unreduced Burau representation in t, row-major, returning strands squared.
// Right blocks are [[1-t,t],[1,0]] or [[0,1],[t^-1,1-t^-1]]. InvalidInputError names out
// for short buffers; NoValueError reports intermediate polynomial overflow, possibly after partial writes.
func BurauMatrix(b *BraidWord, out []LaurentPoly) (int, error) {
	n := b.Strands()
	count := n * n
	if len(out) < count {
		return 0, &InvalidInputError{"out", "the matrix needs strands squared entries"}
	}
	clear(out[:count])
	for i := 0; i < count; i += n + 1 {
		out[i] = LaurentPolyOne()
	}
	for _, l := range b.Letters() {
		i := int(braidAbs(l)) - 1
		for r := 0; r < count; r += n {
			left, right, e := burauColumns(out[r+i], out[r+i+1], l > 0)
			if e != nil {
				return 0, e
			}
			out[r+i], out[r+i+1] = left, right
		}
	}
	return count, nil
}

func burauColumns(left, right LaurentPoly, positive bool) (LaurentPoly, LaurentPoly, error) {
	if positive {
		shift, e := left.Shifted(1)
		if e != nil {
			return LaurentPoly{}, LaurentPoly{}, e
		}
		sum, e := left.CheckedSub(shift)
		if e != nil {
			return LaurentPoly{}, LaurentPoly{}, e
		}
		sum, e = sum.CheckedAdd(right)
		return sum, shift, e
	}
	shift, e := right.Shifted(-1)
	if e != nil {
		return LaurentPoly{}, LaurentPoly{}, e
	}
	sub, e := right.CheckedSub(shift)
	if e != nil {
		return LaurentPoly{}, LaurentPoly{}, e
	}
	sum, e := left.CheckedAdd(sub)
	return shift, sum, e
}
