package com.ricemath.knots;

/**
 * A polynomial in v and z. The entry coeffs[a + 32][b + 12] is the coefficient of v^a z^b, with a
 * from -32 to 31 and b from -12 to 19.
 *
 * @param coeffs the table of 64 rows of 32 coefficients
 */
public record Poly2(long[][] coeffs) {
    /**
     * Return one coefficient.
     *
     * @param a the exponent of v, from -32 to 31
     * @param b the exponent of z, from -12 to 19
     * @return the coefficient
     */
    public long coefficient(int a, int b) {
        return coeffs[a + 32][b + 12];
    }
}
