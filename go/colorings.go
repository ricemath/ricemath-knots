package knots

import "math/big"

// FoxColoringCount returns the unitless count p^(arcs-rank) over GF(p), including
// constant colorings. InvalidInputError names p unless p is prime below 2^16;
// NoValueError reports a count exceeding uint128. The unknot has p colorings.
func FoxColoringCount(pd *PdCode, p uint32) (*big.Int, error) {
	if !coloringPrime(p) {
		return nil, &InvalidInputError{"p", "must be a prime below 2^16"}
	}
	matrix, width := coloringMatrix(pd, p)
	rank := coloringRank(&matrix, pd.CrossingCount(), width, p)
	// Nullity is between zero and the 128-column limit.
	return coloringPower(p, uint32((width-rank)&255))
}

// IsTricolorable reports whether the unitless Fox matrix nullity over GF(3)
// is at least two. It returns false for the unknot and cannot overflow or error.
func IsTricolorable(pd *PdCode) bool {
	matrix, width := coloringMatrix(pd, 3)
	return width-coloringRank(&matrix, pd.CrossingCount(), width, 3) >= 2
}

// FoxColoringCountMod returns the unitless product of prime-power kernel sizes
// modulo n, including constant colorings. InvalidInputError names n outside
// 2 <= n < 2^16; NoValueError reports a count exceeding uint128.
func FoxColoringCountMod(pd *PdCode, n uint32) (*big.Int, error) {
	return coloringMod(pd, n, true)
}

// IsFoxColorable reports whether a unitless Fox coloring modulo n uses more
// than one color, by comparing kernel exponents with constant-color exponents.
// InvalidInputError names n outside 2 <= n < 2^16. Counts never overflow.
func IsFoxColorable(pd *PdCode, n uint32) (bool, error) {
	flag, err := coloringMod(pd, n, false)
	if err != nil {
		return false, err
	}
	return flag.Sign() != 0, nil
}

func coloringPrime(p uint32) bool {
	if p < 2 || p >= 1<<16 {
		return false
	}
	if p == 2 {
		return true
	}
	if p%2 == 0 {
		return false
	}
	for divisor := uint32(3); divisor*divisor <= p; divisor += 2 {
		if p%divisor == 0 {
			return false
		}
	}
	return true
}

func coloringChecked(v *big.Int) error {
	if v.BitLen() > 128 {
		return &NoValueError{"the result or an intermediate value does not fit the integer type"}
	}
	return nil
}

func coloringPower(base, exponent uint32) (*big.Int, error) {
	acc, factor := big.NewInt(1), big.NewInt(int64(base))
	for exponent > 0 {
		if exponent&1 != 0 {
			if err := coloringChecked(acc.Mul(acc, factor)); err != nil {
				return nil, err
			}
		}
		exponent >>= 1
		if exponent == 0 {
			break
		}
		if err := coloringChecked(factor.Mul(factor, factor)); err != nil {
			return nil, err
		}
	}
	return acc, nil
}

func coloringMod(pd *PdCode, n uint32, count bool) (*big.Int, error) {
	if n < 2 || n >= 1<<16 {
		return nil, &InvalidInputError{"n", "must satisfy 2 <= n < 2^16"}
	}
	result := new(big.Int)
	if count {
		result.SetInt64(1)
	}
	for remaining, prime := n, uint32(2); remaining > 1; prime++ {
		if prime*prime > remaining {
			prime = remaining
		}
		power, exponent := uint32(1), uint32(0)
		for remaining%prime == 0 {
			remaining /= prime
			power *= prime
			exponent++
		}
		if exponent == 0 {
			continue
		}
		kernel := coloringKernel(pd, prime, power, exponent)
		if !count {
			if kernel > exponent {
				return big.NewInt(1), nil
			}
			continue
		}
		factor, err := coloringPower(prime, kernel)
		if err != nil {
			return nil, err
		}
		if err = coloringChecked(result.Mul(result, factor)); err != nil {
			return nil, err
		}
	}
	return result, nil
}

func coloringArcs(pd *PdCode) ([129]int, int) {
	var owner [129]int
	for i := range owner {
		owner[i] = -1
	}
	var opens [129]bool
	for x := range pd.CrossingCount() {
		r, _ := pd.Roles(x)
		opens[r.UnderOut] = true
	}
	count := 0
	for x := range pd.CrossingCount() {
		r, _ := pd.Roles(x)
		coloringPaint(pd, &opens, &owner, r.UnderOut, count)
		count++
	}
	for start := 1; start <= pd.EdgeCount(); start++ {
		if owner[start] != -1 {
			continue
		}
		edge := uint8(start)
		for range 128 {
			owner[edge] = count
			next, ok := pd.NextEdge(edge)
			if !ok || int(next) == start {
				break
			}
			edge = next
		}
		count++
	}
	return owner, count
}

func coloringPaint(pd *PdCode, opens *[129]bool, owner *[129]int, edge uint8, id int) {
	for range 128 {
		if owner[edge] != -1 {
			return
		}
		owner[edge] = id
		next, ok := pd.NextEdge(edge)
		if !ok || opens[next] {
			return
		}
		edge = next
	}
}

type coloringRows [64][128]uint16

func coloringMatrix(pd *PdCode, modulus uint32) (coloringRows, int) {
	var matrix coloringRows
	if pd.CrossingCount() == 0 {
		return matrix, 1
	}
	owner, width := coloringArcs(pd)
	for x := range pd.CrossingCount() {
		r, _ := pd.Roles(x)
		for _, term := range []struct {
			edge uint8
			add  uint32
		}{{r.OverIn, 2}, {r.UnderIn, modulus - 1}, {r.UnderOut, modulus - 1}} {
			arc := owner[term.edge]
			matrix[x][arc] = coloringResidue(uint32(matrix[x][arc])+term.add, modulus)
		}
	}
	return matrix, width
}

func coloringModPower(base, exponent, modulus uint32) uint32 {
	acc := uint32(1)
	for exponent > 0 {
		if exponent&1 != 0 {
			acc = (acc * base) % modulus
		}
		exponent >>= 1
		if exponent > 0 {
			base = (base * base) % modulus
		}
	}
	return acc
}

func coloringRank(matrix *coloringRows, height, width int, p uint32) int {
	rank := 0
	for column := range width {
		pivot := rank
		for pivot < height && matrix[pivot][column] == 0 {
			pivot++
		}
		if pivot == height {
			continue
		}
		matrix[rank], matrix[pivot] = matrix[pivot], matrix[rank]
		inverse := coloringModPower(uint32(matrix[rank][column]), p-2, p)
		for c := range width {
			matrix[rank][c] = coloringResidue(uint32(matrix[rank][c])*inverse, p)
		}
		for r := range height {
			if r == rank {
				continue
			}
			factor := uint32(matrix[r][column])
			for c := range width {
				product := (factor * uint32(matrix[rank][c])) % p
				matrix[r][c] = coloringResidue(uint32(matrix[r][c])+p-product, p)
			}
		}
		rank++
	}
	return rank
}

func coloringValuation(value, prime uint32) uint32 {
	exponent := uint32(0)
	for value != 0 && value%prime == 0 {
		value /= prime
		exponent++
	}
	return exponent
}

func coloringInverse(value, q uint32) uint32 {
	a, b, x, y := int64(value), int64(q), int64(1), int64(0)
	for b != 0 {
		quotient := a / b
		a, b = b, a%b
		x, y = y, x-quotient*y
	}
	return uint32(((x%int64(q) + int64(q)) % int64(q)) & 0xffff)
}

// Choose the first minimum-valuation entry, preserving row-major tie order.
func coloringPivot(matrix *coloringRows, height, width, rank int, prime uint32) (int, int) {
	row, column := -1, -1
	best := ^uint32(0)
	for r := rank; r < height; r++ {
		for c := rank; c < width; c++ {
			value := uint32(matrix[r][c])
			if value == 0 {
				continue
			}
			if v := coloringValuation(value, prime); v < best {
				row, column, best = r, c, v
			}
		}
	}
	return row, column
}

// Minimum valuation makes every remaining entry divisible by the pivot p-part.
// Unit normalization and row/column operations preserve the kernel size.
func coloringKernel(pd *PdCode, prime, q, exponent uint32) uint32 {
	if pd.CrossingCount() == 0 {
		return exponent
	}
	matrix, width := coloringMatrix(pd, q)
	rank, total := 0, uint32(0)
	for rank < min(pd.CrossingCount(), width) {
		row, col := coloringPivot(&matrix, pd.CrossingCount(), width, rank, prime)
		if row < 0 {
			break
		}
		matrix[rank], matrix[row] = matrix[row], matrix[rank]
		for r := range matrix {
			matrix[r][rank], matrix[r][col] = matrix[r][col], matrix[r][rank]
		}
		v := coloringValuation(uint32(matrix[rank][rank]), prime)
		divisor := uint32(1)
		for range v {
			divisor *= prime
		}
		inverse := coloringInverse(uint32(matrix[rank][rank])/divisor, q)
		for c := rank; c < width; c++ {
			matrix[rank][c] = coloringResidue(uint32(matrix[rank][c])*inverse, q)
		}
		for r := rank + 1; r < pd.CrossingCount(); r++ {
			factor := uint32(matrix[r][rank]) / divisor
			for c := rank; c < width; c++ {
				product := (factor * uint32(matrix[rank][c])) % q
				matrix[r][c] = coloringResidue(uint32(matrix[r][c])+q-product, q)
			}
		}
		for c := rank + 1; c < width; c++ {
			matrix[rank][c] = 0
		}
		total += v
		rank++
	}
	return uint32(exponent*uint32((width-rank)&255)) + total
}

// All supported moduli are below 2^16; the mask states the residue bound.
func coloringResidue(value, modulus uint32) uint16 {
	return uint16((value % modulus) & 0xffff)
}
