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

func reduceWords(w []int8) []int8 {
	for {
		j, k, ok := findHandle(w)
		if !ok {
			return w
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
			alexRequire(len(next) <= MaxWorkLetters, workWordError())
		}
		next = append(next, w[k+1:]...)
		alexRequire(len(next) <= MaxWorkLetters, workWordError())
		w = next
	}
}
func workWordError() error { return &NoValueError{"the work word passes MAX_WORK_LETTERS letters"} }

// HandleReduce applies earliest-ending handle substitutions, returning a word on b's strands (unitless).
// NoValueError reports work above 4096 letters or a reduced result above 64 letters.
func HandleReduce(b *BraidWord) (result BraidWord, err error) {
	defer alexRecover(&err)
	w := reduceWords(b.Letters())
	if len(w) > 64 {
		return BraidWord{}, &NoValueError{"the reduced word has more than MAX_LETTERS letters"}
	}
	return NewBraidWord(b.Strands(), w)
}

// IsTrivialBraid tests whether handle reduction is empty, dimensionless; NoValueError reports work capacity.
func IsTrivialBraid(b *BraidWord) (bool, error) {
	empty := BraidWord{strands: b.Strands()}
	return BraidsEqual(&empty, b)
}

// BraidsEqual tests whether a^-1*b reduces to empty, dimensionless.
// InvalidInputError names b for differing strands; NoValueError reports work capacity.
func BraidsEqual(a, b *BraidWord) (bool, error) {
	order, e := SigmaCompare(a, b)
	return e == nil && order == 0, e
}

// SigmaCompare returns -1, 0 or 1 in the Dehornoy order, from the least-index sign of reduced a^-1*b.
// The result is dimensionless; InvalidInputError names b for differing strands, NoValueError reports capacity.
func SigmaCompare(a, b *BraidWord) (order int, err error) {
	defer alexRecover(&err)
	if a.Strands() != b.Strands() {
		return 0, &InvalidInputError{"b", "must have the strands of a"}
	}
	inverse := a.Inverse()
	w := reduceWords(append(inverse.Letters(), b.Letters()...))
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
func BurauMatrix(b *BraidWord, out []LaurentPoly) (count int, err error) {
	defer alexRecover(&err)
	n := b.Strands()
	count = n * n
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
			out[r+i], out[r+i+1] = burauColumns(out[r+i], out[r+i+1], l > 0)
		}
	}
	return count, nil
}

func burauColumns(left, right LaurentPoly, positive bool) (LaurentPoly, LaurentPoly) {
	if positive {
		shift := alexValue(left.Shifted(1))
		return alexValue(alexValue(left.CheckedSub(shift)).CheckedAdd(right)), shift
	}
	shift := alexValue(right.Shifted(-1))
	return shift, alexValue(left.CheckedAdd(alexValue(right.CheckedSub(shift))))
}
