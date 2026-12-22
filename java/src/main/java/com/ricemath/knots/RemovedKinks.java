package com.ricemath.knots;

/**
 * The result of removing the kinks of a diagram.
 *
 * @param diagram the diagram without kinks
 * @param circles the number of circles that were dropped
 */
public record RemovedKinks(PdCode diagram, long circles) {
}
