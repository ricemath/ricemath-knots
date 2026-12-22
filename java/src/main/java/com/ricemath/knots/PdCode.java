package com.ricemath.knots;

/**
 * A planar diagram. Each crossing has four edge labels, counterclockwise from the incoming under
 * edge. Labels run from 1 to twice the number of crossings. There are at most 64 crossings.
 *
 * @param crossings the crossings, each an array of four labels
 * @param signs the sign of each crossing (+1 or -1) on a result; an input does not need it, so it
 *     may be an empty array
 */
public record PdCode(int[][] crossings, int[] signs) {
    /**
     * Make a diagram that has no signs, to use as an input.
     *
     * @param crossings the crossings, each an array of four labels
     * @return the diagram
     */
    public static PdCode of(int[][] crossings) {
        return new PdCode(crossings, new int[0]);
    }
}
