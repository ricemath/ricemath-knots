@file:JvmName("KnotsKt")

package com.ricemath.knots.kotlin

import com.ricemath.knots.Braid
import com.ricemath.knots.Laurent
import com.ricemath.knots.PdCode
import com.ricemath.knots.Poly2
import com.ricemath.knots.RemovedKinks
import java.math.BigInteger
import com.ricemath.knots.Knots as JavaKnots

/**
 * Kotlin layer over the Java package `com.ricemath.knots`. Each function calls the Java method of the
 * same name. The layer does no calculation and makes no native call. A failed call throws
 * `com.ricemath.knots.KnotsException`.
 */

/**
 * Make a diagram from the crossings.
 *
 * @param crossings one list of four labels for each crossing, in the order of a PD code
 * @return the checked diagram
 */
public fun pdCodeOf(crossings: List<List<Int>>): PdCode =
    PdCode.of(Array(crossings.size) { crossings[it].toIntArray() })

/**
 * Make a braid word.
 *
 * @param strands the number of strands, 2 to 16
 * @param letters the letters; letter k means that strand k and strand k+1 cross, the sign gives the way
 * @return the braid
 */
public fun braidOf(strands: Int, letters: List<Int> = emptyList()): Braid = Braid(strands, letters.toIntArray())

/**
 * Give the version text of the core library.
 *
 * @return the version text
 */
public fun version(): String = JavaKnots.version()

/**
 * Alexander polynomial in t.
 *
 * @param pd the diagram
 * @return the polynomial, with `low` and `coeffs`
 */
public fun alexanderPolynomial(pd: PdCode): Laurent = JavaKnots.alexanderPolynomial(pd)

/**
 * Conway polynomial.
 *
 * @param pd the diagram
 * @return the polynomial, with `low` and `coeffs`
 */
public fun conwayPolynomial(pd: PdCode): Laurent = JavaKnots.conwayPolynomial(pd)

/**
 * Determinant of a knot or link.
 *
 * @param pd the diagram
 * @return the determinant
 */
public fun knotDeterminant(pd: PdCode): BigInteger = JavaKnots.knotDeterminant(pd)

/**
 * Kauffman bracket.
 *
 * @param pd the diagram
 * @return the polynomial, with `low` and `coeffs`
 */
public fun kauffmanBracket(pd: PdCode): Laurent = JavaKnots.kauffmanBracket(pd)

/**
 * Jones polynomial.
 *
 * @param pd the diagram
 * @return the polynomial, with `low` and `coeffs`
 */
public fun jonesPolynomial(pd: PdCode): Laurent = JavaKnots.jonesPolynomial(pd)

/**
 * Test if a diagram has a non-constant Fox colouring modulo 3.
 *
 * @param pd the diagram
 * @return true when it has one
 */
public fun isTricolorable(pd: PdCode): Boolean = JavaKnots.isTricolorable(pd)

/**
 * Reduce a braid by handle reduction.
 *
 * @param braid the braid
 * @return the reduced braid
 */
public fun handleReduce(braid: Braid): Braid = JavaKnots.handleReduce(braid)

/**
 * Test if a braid is the trivial braid.
 *
 * @param braid the braid
 * @return true when it is trivial
 */
public fun isTrivialBraid(braid: Braid): Boolean = JavaKnots.isTrivialBraid(braid)

/**
 * Test if two braid words give the same braid.
 *
 * @param first the first braid
 * @param second the second braid
 * @return true when they are equal
 */
public fun braidsEqual(first: Braid, second: Braid): Boolean = JavaKnots.braidsEqual(first, second)

/**
 * Compare two braids in the Dehornoy order.
 *
 * @param first the first braid
 * @param second the second braid
 * @return a negative number, zero or a positive number
 */
public fun sigmaCompare(first: Braid, second: Braid): Int = JavaKnots.sigmaCompare(first, second)

/**
 * Count the Fox colourings of a diagram modulo a prime.
 *
 * @param pd the diagram
 * @param p the prime modulus, 3 by default
 * @return the number of colourings
 */
public fun foxColoringCount(pd: PdCode, p: Long = 3): BigInteger = JavaKnots.foxColoringCount(pd, p)

/**
 * HOMFLY-PT polynomial.
 *
 * @param pd the diagram
 * @return the polynomial in v and z
 */
public fun homflyPolynomial(pd: PdCode): Poly2 = JavaKnots.homflyPolynomial(pd)

/**
 * Count the loops of a diagram.
 *
 * @param pd the diagram
 * @return the number of loops
 */
public fun componentCount(pd: PdCode): Long = JavaKnots.componentCount(pd)

/**
 * Sum of the signs of the crossings.
 *
 * @param pd the diagram
 * @return the writhe
 */
public fun writhe(pd: PdCode): Int = JavaKnots.writhe(pd)

/**
 * Linking number of two loops.
 *
 * @param pd the diagram
 * @param first the number of the first loop, from 0
 * @param second the number of the second loop, from 0
 * @return the linking number
 */
public fun linkingNumber(pd: PdCode, first: Long = 0, second: Long = 1): Int =
    JavaKnots.linkingNumber(pd, first, second)

/**
 * Mirror image of a diagram.
 *
 * @param pd the diagram
 * @return the mirror diagram
 */
public fun mirror(pd: PdCode): PdCode = JavaKnots.mirror(pd)

/**
 * Count the Seifert circles.
 *
 * @param pd the diagram
 * @return the number of circles
 */
public fun seifertCircleCount(pd: PdCode): Long = JavaKnots.seifertCircleCount(pd)

/**
 * Test if a diagram is alternating.
 *
 * @param pd the diagram
 * @return true when it is
 */
public fun isAlternating(pd: PdCode): Boolean = JavaKnots.isAlternating(pd)

/**
 * Closure of a braid.
 *
 * @param braid the braid
 * @return the diagram of the closed loop
 */
public fun braidClosure(braid: Braid): PdCode = JavaKnots.braidClosure(braid)

/**
 * Sum of the signs of the letters of a braid.
 *
 * @param braid the braid
 * @return the exponent sum
 */
public fun exponentSum(braid: Braid): Int = JavaKnots.exponentSum(braid)

/**
 * Arf invariant.
 *
 * @param pd the diagram
 * @return 0 or 1
 */
public fun arfInvariant(pd: PdCode): Int = JavaKnots.arfInvariant(pd)

/**
 * Count the Fox colourings modulo a number.
 *
 * @param pd the diagram
 * @param modulus the modulus
 * @return the number of colourings
 */
public fun foxColoringCountMod(pd: PdCode, modulus: Long): BigInteger = JavaKnots.foxColoringCountMod(pd, modulus)

/**
 * Test if a diagram has a non-constant Fox colouring modulo a number.
 *
 * @param pd the diagram
 * @param modulus the modulus, 3 by default
 * @return true when it has one
 */
public fun isFoxColorable(pd: PdCode, modulus: Long = 3): Boolean = JavaKnots.isFoxColorable(pd, modulus)

/**
 * Burau matrix of a braid.
 *
 * @param braid the braid
 * @return the entries, row by row
 */
public fun burauMatrix(braid: Braid): List<Laurent> = JavaKnots.burauMatrix(braid)

/**
 * Count the circles of the all-A state.
 *
 * @param pd the diagram
 * @return the number of circles
 */
public fun allAStateCircles(pd: PdCode): Long = JavaKnots.allAStateCircles(pd)

/**
 * Count the circles of the all-B state.
 *
 * @param pd the diagram
 * @return the number of circles
 */
public fun allBStateCircles(pd: PdCode): Long = JavaKnots.allBStateCircles(pd)

/**
 * Test if a diagram is plus-adequate.
 *
 * @param pd the diagram
 * @return true when it is
 */
public fun isPlusAdequate(pd: PdCode): Boolean = JavaKnots.isPlusAdequate(pd)

/**
 * Test if a diagram is minus-adequate.
 *
 * @param pd the diagram
 * @return true when it is
 */
public fun isMinusAdequate(pd: PdCode): Boolean = JavaKnots.isMinusAdequate(pd)

/**
 * Lower bound of the braid index.
 *
 * @param pd the diagram
 * @return the bound
 */
public fun braidIndexLowerBound(pd: PdCode): Long = JavaKnots.braidIndexLowerBound(pd)

/**
 * Count the kinks of a diagram.
 *
 * @param pd the diagram
 * @return the number of kinks
 */
public fun kinkCount(pd: PdCode): Long = JavaKnots.kinkCount(pd)

/**
 * Remove the kinks of a diagram.
 *
 * @param pd the diagram
 * @return the simpler diagram in `diagram`, and the number of circles in `circles`
 */
public fun removeKinks(pd: PdCode): RemovedKinks = JavaKnots.removeKinks(pd)
