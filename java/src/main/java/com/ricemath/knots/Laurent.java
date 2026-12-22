package com.ricemath.knots;

/**
 * A Laurent polynomial. The entry coeffs[k] is the coefficient of the power low + k of the variable.
 *
 * @param low the lowest exponent
 * @param coeffs the coefficients from the lowest exponent up
 */
public record Laurent(int low, long[] coeffs) {
}
