package com.ricemath.knots;

/**
 * A braid word. Letter k (from 1 to strands minus 1) means that strand k and strand k+1 cross; the
 * sign tells in which way. There are 2 to 16 strands and at most 64 letters.
 *
 * @param strands the number of strands
 * @param letters the letters
 */
public record Braid(int strands, int[] letters) {
}
